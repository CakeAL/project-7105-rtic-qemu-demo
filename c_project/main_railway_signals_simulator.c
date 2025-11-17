#include <stdio.h>
#include "FreeRTOS.h"
#include "task.h"
#include "timers.h"
#include "queue.h"
#include "semphr.h"

#define NUM_BLOCKS 5 // 5个运行区间
#define TRAIN_TASK_PRIORITY (tskIDLE_PRIORITY + 1)
#define DISPATCHER_TASK_PRIORITY (tskIDLE_PRIORITY + 1)
#define SIGNAL_TASK_PRIORITY (tskIDLE_PRIORITY + 2)
#define TRAIN_MOVE_PRIORITY (tskIDLE_PRIORITY + 3)
#define LOGGER_TASK_PRIORITY (tskIDLE_PRIORITY)

// 信号灯状态
typedef enum
{
    RED,
    YELLOW,
    GREEN
} SignalState;

// 模拟运行区间
static int trackBlocks[NUM_BLOCKS] = {0};
// 每个区间后的信号灯状态
static SignalState signalStates[NUM_BLOCKS] = {0}; // 默认为 RED
static QueueHandle_t trainMoveQueue = NULL;

static void TrainApproachTask(void *pvParameters);
static void PrintSignalStates(void *pvParameters);
static void DispatcherTask(void *pvParameters);
static void UpdateSignalTask(void *pvParameters);
static void TrainMoveTask(void *pvParameters);

void main_railway_signals_simulator(void)
{
    trainMoveQueue = xQueueCreate(5, sizeof(int));
    if (trainMoveQueue != NULL)
    {
        xTaskCreate(TrainApproachTask, "Train", configMINIMAL_STACK_SIZE, NULL, TRAIN_TASK_PRIORITY, NULL);
        xTaskCreate(DispatcherTask, "Dispatcher", configMINIMAL_STACK_SIZE, NULL, DISPATCHER_TASK_PRIORITY, NULL);
        xTaskCreate(UpdateSignalTask, "Signal", configMINIMAL_STACK_SIZE, NULL, SIGNAL_TASK_PRIORITY, NULL);
        xTaskCreate(PrintSignalStates, "Logger", configMINIMAL_STACK_SIZE, NULL, LOGGER_TASK_PRIORITY, NULL);
        xTaskCreate(TrainMoveTask, "TrainMove", configMINIMAL_STACK_SIZE, NULL, TRAIN_MOVE_PRIORITY, NULL);
        vTaskStartScheduler();
    }
    for (;;)
    {
    }
}

// 模拟列车接近
static void TrainApproachTask(void *pvParameters)
{
    /* Prevent the compiler warning about the unused parameter. */
    (void)pvParameters;
    TickType_t xNextWakeTime = xTaskGetTickCount();
    int trainBlock = 0;

    for (;;)
    {
        // 每4s模拟一个列车接近，进入第一个区间
        vTaskDelayUntil(&xNextWakeTime, pdMS_TO_TICKS(4000));
        if (trackBlocks[0] == 0)
        {
            trackBlocks[0] = 1; // 车辆进入第一个区间
            printf("[Train] Train approaches block %d\r\n", trainBlock);
        }
    }
}

// 调度车辆前进
static void DispatcherTask(void *pvParameters)
{
    /* Prevent the compiler warning about the unused parameter. */
    (void)pvParameters;
    int currBlock; // 列车当前所在区间
    for (;;)
    {
        // 模拟列车需要1s前进或等待一个区间
        vTaskDelay(pdMS_TO_TICKS(1000));
        for (int i = 0; i < NUM_BLOCKS; i++)
        {
            if (trackBlocks[i] == 1)
            {
                currBlock = i;
                // 信号灯不为红色，那么前进
                if (signalStates[currBlock] != RED)
                {
                    xQueueSend(trainMoveQueue, &currBlock, 0);
                }
            }
        }
    }
}

// 车辆收到前进信号，并前进
static void TrainMoveTask(void *pvParameters)
{
    /* Prevent the compiler warning about the unused parameter. */
    (void)pvParameters;
    int currBlock;
    for (;;)
    {
        if (xQueueReceive(trainMoveQueue, &currBlock, portMAX_DELAY))
        {
            trackBlocks[currBlock] = 0; // 该列车离开该区间
            int nextBlock = currBlock + 1;
            if (nextBlock >= NUM_BLOCKS)
            {
                continue; // 列车已到达终点
            }
            trackBlocks[nextBlock] = 1; // 该列车进入下一个区间
        }
    }
}

// 更新信号灯
static void UpdateSignalTask(void *pvParameters)
{
    /* Prevent the compiler warning about the unused parameter. */
    (void)pvParameters;
    TickType_t xNextWakeTime = xTaskGetTickCount();
    for (;;)
    {
        // 每隔 100ms 更新一次所有信号灯
        vTaskDelayUntil(&xNextWakeTime, pdMS_TO_TICKS(100));
        for (int blockIndex = 0; blockIndex < NUM_BLOCKS; blockIndex++)
        {
            if (blockIndex + 1 < NUM_BLOCKS && trackBlocks[blockIndex + 1] == 1)
            {
                // 下一区间有车，信号灯红色，等待
                signalStates[blockIndex] = RED;
            }
            else if (blockIndex + 2 < NUM_BLOCKS && trackBlocks[blockIndex + 2] == 1)
            {
                // 下下区间有车，信号灯黄，前进
                signalStates[blockIndex] = YELLOW;
            }
            else if (trackBlocks[blockIndex] == 1)
            {
                // 当前区间有车，不满足上述条件，信号灯绿色，前进
                signalStates[blockIndex] = GREEN;
            }
            else
            {
                // 当前区间无车，信号灯红色
                signalStates[blockIndex] = RED;
            }
        }
    }
}

static void PrintSignalStates(void *pvParameters)
{
    /* Prevent the compiler warning about the unused parameter. */
    (void)pvParameters;
    for (;;)
    {
        TickType_t xNextWakeTime = xTaskGetTickCount();
        vTaskDelayUntil(&xNextWakeTime, pdMS_TO_TICKS(500));
        printf("[Signal] ");
        for (int i = 0; i < NUM_BLOCKS; i++)
        {
            switch (trackBlocks[i])
            {
            case 0:
                printf("_ ");
                break;
            case 1:
                printf("T ");
                break;
            }
            switch (signalStates[i])
            {
            case RED:
                printf("R ");
                break;
            case YELLOW:
                printf("Y ");
                break;
            case GREEN:
                printf("G ");
                break;
            }
        }
        printf("\r\n");
    }
}
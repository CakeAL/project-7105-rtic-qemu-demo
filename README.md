# Project 7105 FreeRTOS Project

## Introduction

This is a demo project using FreeRTOS and rebuild the project with rtic and Rust.  
This project simluates a railway signals system.   

## Run C Project
> Change the Makefile at `./c_project/build/gcc`, set `FREERTOS_ROOT` to your FreeRTOS root path.
```bash
cd c_project/build/gcc
make clean && make
qemu-system-arm -M mps2-an385 \
 -cpu cortex-m3 \
 -kernel ./output/RTOSDemo.out \
 -monitor mon:stdio
```
> or use VS Code run `Launch QEMU RTOSDemo`

## Run Rust Project
```bash
rustup target add thumbv7m-none-eabi # add target for cortex-m3
cargo run --release
```
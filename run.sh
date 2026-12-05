#!/bin/bash
export PATH=$HOME/.rustup/toolchains/nightly-2026-10-06-x86_64-unknown-linux-gnu/bin:$PATH
cd ~/slime/inhabitants/bugs/home/jxldiff/fuzz && cargo fuzz run diff -- -max_total_time=14400 -rss_limit_mb=3072 -max_len=4096 ../corp

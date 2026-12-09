#!/usr/bin/env bash

files=(
    Cargo.toml
    Makefile
    src/output.rs
    src/main.rs
    update-template.sh
)

for file in "${files[@]}" ; do
    cp --recursive --verbose "${file}" ../../template/"${file}"
done

rsync -vr helpers/ ../../template/helpers

#!/usr/bin/env python3

import sys


def part1(input):
    program = input[0]

    program = [
        {
            "r": 0,
            "o": 1,
            "y": 2,
            "g": 3,
            "b": 4,
            "v": 5,
        }[i]
        for i in program
    ]

    acc = 0
    current = 0
    for instruction in program:
        if instruction == current:
            acc += 6
        else:
            acc += (instruction - current) % 6
        current = instruction

    return acc


def part2(input):
    program = input[0]

    program = [
        {
            "r": 0,
            "o": 1,
            "y": 2,
            "g": 3,
            "b": 4,
            "v": 5,
        }[i]
        for i in program
    ]

    counts = {
        0: 0,
        1: 0,
        2: 0,
        3: 0,
        4: 0,
        5: 0,
    }

    for elem in program:
        counts[elem] += 1

    acc = 0
    current = 0
    for color in [0, 5, 4, 3, 2, 1]:
        if counts[color] == 0:
            continue
        if color == current:
            acc += 6
        else:
            acc += (color - current) % 6
        acc += (counts[color] - 1) * 6
        current = color

    return acc


if sys.argv[1] == "part1":
    if sys.argv[2] == "test":
        with open("test", 'r') as f:
            i = f.read()

        result = part1(i.splitlines())

        assert result == 16, (result, 16)
    elif sys.argv[2] == "solve":
        with open("input", 'r') as f:
            i = f.read()
        print(part1(i.splitlines()))
    else:
        sys.exit(1)
if sys.argv[1] == "part2":
    if sys.argv[2] == "test":
        result = part2(["rybryb"])
        assert result == 32, (result, 32)

        result = part2(["vrvbvg"])
        assert result == 33, (result, 33)

        result = part2(["groovyyoyo"])
        assert result == 55, (result, 55)

        result = part2(["roygbvroygbvroygbv"])
        assert result == 103, (result, 103)
    elif sys.argv[2] == "solve":
        with open("input", 'r') as f:
            i = f.read()
        print(part2(i.splitlines()))
    else:
        sys.exit(1)
else:
    sys.exit(1)

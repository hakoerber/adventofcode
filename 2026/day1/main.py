#!/usr/bin/env python3

import sys


def part1(input):
    input = [i.strip() for i in input]
    input = [i for i in input if i != ""]
    input = [int(i) for i in input]
    input = sorted(input)

    counts = {}
    for elem in input:
        if elem in counts:
            counts[elem] += 1
        else:
            counts[elem] = 1

    keys = list(counts.keys())
    keys.sort(key=counts.__getitem__, reverse=True)

    biggest_keys = keys[0:3]

    return biggest_keys[0] * biggest_keys[1] * biggest_keys[2]


def part2(input):
    input = [i.strip() for i in input]
    input = [i for i in input if i != ""]
    input = [int(i) for i in input]
    input = sorted(input)

    counts = {}
    for elem in input:
        if elem in counts:
            counts[elem] += 1
        else:
            counts[elem] = 1

    keys = list(counts.keys())
    keys.sort(key=counts.__getitem__)

    biggest_keys = keys[0:3]

    return biggest_keys[0] * biggest_keys[1] * biggest_keys[2]


if sys.argv[1] == "part1":
    if sys.argv[2] == "test":
        with open("test", 'r') as f:
            i = f.read()

        result = part1(i.splitlines())

        assert result == 186276
    elif sys.argv[2] == "solve":
        with open("input", 'r') as f:
            i = f.read()
        print(part1(i.splitlines()))
    else:
        sys.exit(1)
if sys.argv[1] == "part2":
    if sys.argv[2] == "test":
        with open("test", 'r') as f:
            i = f.read()

        result = part2(i.splitlines())

        assert result == 193050
    elif sys.argv[2] == "solve":
        with open("input", 'r') as f:
            i = f.read()
        print(part2(i.splitlines()))
    else:
        sys.exit(1)
else:
    sys.exit(1)

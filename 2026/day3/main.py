#!/usr/bin/env python3

import sys


def part1(input):
    grid = [[c == "#" for c in line] for line in input.splitlines()]

    width = len(grid[0])
    height = len(grid)

    acc = 0

    for y in range(height):
        for x in range(width):
            if grid[y][x]:
                # found a tree

                if x == width - 1:
                    # already at the right edge
                    continue

                # look for the right edge
                for x2 in range(x + 1, width):
                    if grid[y][x2]:
                        # another tree found
                        distance = x2 - x

                        # check the other edges
                        if y + distance >= height:
                            continue
                        if grid[y + distance][x] and grid[y + distance][x2]:
                            acc += 1

    return acc


def part2(input):
    grid = [[c == "#" for c in line] for line in input.splitlines()]

    width = len(grid[0])
    height = len(grid)

    acc = 0

    for y in range(height):
        for x in range(width):
            if grid[y][x]:
                # found a tree

                if x == width - 1:
                    # already at the right edge
                    continue

                # we look for the top right edge not just straight to the
                # right, but also downwards from each right position.
                for rotation in range(height - y):
                    for x2 in range(x + 1, width):
                        if grid[y + rotation][x2]:
                            # another tree found

                            distance = x2 - x

                            # try:
                            if y + distance + rotation >= height:
                                continue
                            if x - rotation < 0:
                                continue

                            bottom_left = grid[y + distance][x - rotation]
                            bottom_right = grid[y + distance + rotation][x2 - rotation]

                            if bottom_left and bottom_right:
                                acc += 1
                    rotation += 1

    return acc


if sys.argv[1] == "part1":
    if sys.argv[2] == "test":
        for test in range(1, 11):
            expected = {
                1: 1,
                2: 1,
                3: 1,
                4: 1,
                5: 2,
                6: 2,
                7: 2,
                8: 2,
                9: 5,
                10: 30,
            }[test]

            with open(f"test{test}", "r") as f:
                i = f.read()
                result = part1(i)

                assert result == expected, (result, expected)
                print(f"{test} ok")

    elif sys.argv[2] == "solve":
        with open("input", "r") as f:
            i = f.read()
        print(part1(i))
    else:
        sys.exit(1)
if sys.argv[1] == "part2":
    if sys.argv[2] == "test":
        for test in range(1, 9):
            expected = {
                1: 1,
                2: 1,
                3: 1,
                4: 1,
                5: 6,
                6: 6,
                7: 5,
                8: 196,
            }[test]

            with open(f"test2-{test}", "r") as f:
                i = f.read()
                result = part2(i)

                assert result == expected, (result, expected)
                print(f"{test} ok")

    elif sys.argv[2] == "solve":
        with open("input", "r") as f:
            i = f.read()
        print(part2(i))
    else:
        sys.exit(1)
else:
    sys.exit(1)

# Day 3: Foggy Forest, Part 1
# Basic solution
# Time complexity: O(n * u * min(n, u))
# Space complexity: O(n * u)
# Where n is the number of rows, and u is the number of columns

# Notes: Since our input will be square, this is essentially n^3
# Notes: This solution is bad (optimization wise), I'm almost certain there's a mathematical solution (involving dot product?) that I can't recall at the moment
# Notes: There's also a bunch of technical (non-logical/algorithm) optimizations like improving the reader, doing SIMD, binary array instead of char, etc.

FILE_PATH = "../.input"
TREE = '#'
GROUND = '.'

def main():
    contents = open(FILE_PATH, "r")

    forest = []

    for line in contents:
        row = []
        for ch in line.strip():
            row.append(ch)
        forest.append(row)

    #print(f"DEBUG: {forest}")

    height = len(forest)
    width = len(forest[0])
    answer = 0

    #print(f"DEBUG: Forest is {width}x{height}")

    for i, row in enumerate(forest):
        for j, tile in enumerate(row):
            if tile == TREE:
                #print(f"DEBUG: init forest[{i}][{j}] == {tile}")
                diag_i = i+1
                diag_j = j+1
                while diag_i < height and diag_j < width:
                    if forest[diag_i][diag_j] == TREE:  # Diagonal contains tree
                        #print(f"DEBUG: diag forest[{diag_i}][{diag_j}] == {forest[diag_i][diag_j]}")
                        if forest[i][diag_j] == TREE:
                            #print(f"DEBUG: top-corner forest[{i}][{diag_j}] == {forest[i][diag_j]}")
                            if forest[diag_i][j] == TREE:
                                #print(f"DEBUG: bot-corner forest[{diag_i}][{j}] == {forest[diag_i][j]}")
                                answer += 1
                    diag_i += 1
                    diag_j += 1

    print(f"Answer: {answer}")

if __name__ == "__main__":
    main()

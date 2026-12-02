# Day 1: Dusty Shed, Part 1
# Basic solution
# Time complexity: O(n + u log u)
# Space complexity: O(u)
# Where n is the number of ids and u is the number of distinct ids

# Notes: This is ok for this puzzle, the u log u is from sorting the ids dict.
# Notes: A normal list could be a better approach here, especially with the small number/size of ids
# Notes: Further optimizations could be made even within this solution, like not building the full sorted ids dict

import math

FILE_PATH = "../.input"
GET_COUNT = 3

def main():
    contents = open(FILE_PATH, "r")

    ids = {}  # Dict for key:value pairs for each ID and count of occurrences

    for line in contents:
        idnum = int(line)

        ids[idnum] = ids.get(idnum, 0) + 1  # Creates new key with value 0 (if not found) and appends 1 to current count

    sorted_ids = {}  # Another dict, since Python dicts are ordered
    for idnum in sorted(ids, key=ids.get, reverse=True):  # Sort (by value) in ascending order
        sorted_ids[idnum] = ids[idnum]

    answer = math.prod(list(sorted_ids.keys())[:GET_COUNT])  # Gets first 3 keys and multiplies them

    #print(f"DEBUG: {ids}")
    #print(f"DEBUG: {sorted_ids}")
    print(f"Answer: {answer}")

if __name__ == "__main__":
    main()

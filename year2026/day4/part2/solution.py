# Day 4: Perilous Pier, Part 2
# Basic solution
# Time complexity: O(n^2)
# Space complexity: O(n)
# Where n is the number of barcodes

FILE_PATH = "../.input"
COLORS = ['r', 'o', 'y', 'g', 'b', 'v']
WILDCARD = '?'
UNSET = '_'

def min_instructions(barcode: str) -> int:
    #print(f"DEBUG: Starting barcode: {barcode}")
    for k in range(1, len(barcode) + 1):
        instructions = [UNSET] * k
        works = True

        for i, ch in enumerate(barcode):
            if ch == WILDCARD:
                continue

            idx = i % k  # No pointers moment

            if instructions[idx] == UNSET:
                instructions[idx] = ch
                #print(f"DEBUG: Updated instructions: {''.join(instructions)} ({len(instructions)})")
            elif instructions[idx] != ch:
                #print(f"DEBUG: Failed instructions : {''.join(instructions)} ({len(instructions)})")
                works = False
                break

        if works:
            #print(f"DEBUG: Found instructions  : {''.join(instructions)} ({len(instructions)})")
            return k
    
    exit(1)  # Should be unreachable
    # Any non-empty barcode will be valid with its full length


def main():
    contents = open(FILE_PATH, "r")

    big_barcode = ''.join(contents.readlines()).replace('\n', '')

    answer = min_instructions(big_barcode)

    print(f"Answer: {answer}")

if __name__ == "__main__":
    main()

# Day 4: Perilous Pier, Part 1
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

    answer = 0
    for line in contents:
        answer += min_instructions(line.strip())

    print(f"Answer: {answer}")

if __name__ == "__main__":
    main()

# Original attempt, works, but not with wildcards
# for barcode in contents:
#     barcode = barcode.strip()
#     pattern = ""
#     barcode_length = len(barcode)
#     print(f"DEBUG: Starting barcode: {barcode}")
#     for ch in barcode:
#         pattern += ch
#         i = 0
#         found = False
#         pattern_length = len(pattern)
#         print(f"DEBUG: Trying pattern: {pattern} ({pattern_length})")
#         while i < barcode_length:
#             if barcode[i] == WILDCARD:
#                 i += 1
#                 continue
#             if barcode[i] != pattern[i % pattern_length]:
#                 break
#             if i == barcode_length - 1:
#                 found = True
#                 break
#             i += 1

#         if found == True:
#             print(f"DEBUG: Found pattern: {pattern} ({pattern_length})")
#             answer += pattern_length
#             break
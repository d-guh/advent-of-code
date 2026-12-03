# Day 2: Fulminating Farmland, Part 1
# Basic solution
# Time complexity: O(n)
# Space complexity: O(1)
# Where n is the number of input waypoints.

FILE_PATH = "../.input"
START = 'r'
NUM_POS = 6

# This is basically O(1), dict makes more sense if there are many types of waypoints
def position(ch: char) -> int:
    match ch:  # These values are relative, 0-5 behaves the same as 1-6
        case 'r': return 0
        case 'o': return 1
        case 'y': return 2
        case 'g': return 3
        case 'b': return 4
        case 'v': return 5
        case _: exit(1)

def main():
    contents = open(FILE_PATH, "r")

    # This allows for multiple sets of instructions, one set per line, and we handle newlines etc
    for instruction in contents:
        instruction = instruction.strip()
        answer = 0
        current_position = position(START)

        for waypoint in instruction:
            next_position = position(waypoint)

            # Prevents underflow while wrapping around, clockwise (forward) distance only
            # The -1 ensures that moving to the same waypoint as the current position wraps around, and +1 corrects the real position afterwards
            distance = (next_position + NUM_POS - current_position - 1) % NUM_POS + 1
            answer += distance

            #print(f"DEBUG: {current_position} -> {next_position} ({distance})")

            current_position = next_position

        print(f"Answer: {answer}")

if __name__ == "__main__":
    main()

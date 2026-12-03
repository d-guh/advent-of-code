# Day 2: Fulminating Farmland, Part 2
# Basic solution
# Time complexity: O(n)
# Space complexity: O(1)
# Where n is the number of input waypoints.

# Notes: A bit more is going on than part 1, but it still scales linearly
# exact would be O(n * u) where n is input waypoints and u is types of waypoints, since we loop again for each type

FILE_PATH = "../.input"
START = 'r'
NUM_POS = 6

# This is basically O(1), dict makes more sense if there are many types of waypoints
def position(ch: str) -> int:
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

        counts = [0] * 6

        # Count input and build array of counts (time to GREED)
        for waypoint in instruction:
            pos = position(waypoint)
            counts[pos] += 1

        answer = 0
        remaining = len(instruction)
        current_position = position(START)

        while remaining > 0:
            best_position = 0
            best_distance = 0

            for candidate in range(0, NUM_POS):
                if counts[candidate] == 0:
                    continue

                # Prevents underflow while wrapping around, clockwise (forward) distance only
                # The -1 ensures that moving to the same waypoint as the current position wraps around, and +1 corrects the real position afterwards
                distance = (candidate + NUM_POS - current_position - 1) % NUM_POS + 1

                # Greedy, iterate and update to find the best position
                if distance > best_distance:
                    best_distance = distance
                    best_position = candidate

            next_position = best_position
            counts[next_position] -= 1  # Decrease the remaining counts for the waypoint/position we used
            remaining -= 1  # Decrease total remaining

            answer += best_distance

            #print(f"DEBUG: {current_position} -> {next_position} ({distance})")

            current_position = next_position

        print(f"Answer: {answer}")

if __name__ == "__main__":
    main()

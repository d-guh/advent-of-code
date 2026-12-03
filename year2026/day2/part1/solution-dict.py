# Day 2: Fulminating Farmland, Part 1
# Basic solution
# Time complexity: O(n + u)
# Space complexity: O(u)
# Where n is the number of input waypoints and u is the number of unique waypoints

# Notes: u is constant, in this case u = 6, so its more like:
# Time complexity: O(n)
# Space complexity: O(1)
# From the main solution, but there is also additional overhead for building the dict, though it is more flexible

FILE_PATH = "../.input"
START = 'r'

def main():
    waypoints = "roygbv"
    num_pos = len(waypoints)

    # Accessing this is avg O(1), but you'll only see real benefits if there are many types of waypoints
    positions = dict([(v, k) for k, v in enumerate(waypoints)])

    contents = open(FILE_PATH, "r")

    # This allows for multiple sets of instructions, one set per line, and we handle newlines etc
    for instruction in contents:
        instruction = instruction.strip()
        answer = 0
        current_position = positions.get(START)

        for waypoint in instruction:
            next_position = positions.get(waypoint)

            # Prevents underflow while wrapping around, clockwise (forward) distance only
            # The -1 ensures that moving to the same waypoint as the current position wraps around, and +1 corrects the real position afterwards
            distance = (next_position + num_pos - current_position - 1) % num_pos + 1
            answer += distance

            #print(f"DEBUG: {current_position} -> {next_position} ({distance})")

            current_position = next_position

        print(f"Answer: {answer}")

if __name__ == "__main__":
    main()

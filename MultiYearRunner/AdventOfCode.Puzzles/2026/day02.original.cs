namespace AdventOfCode.Puzzles._2026;

[Puzzle(2026, 02, CodeType.Original)]
public sealed class Day_02_Original : IPuzzle
{
    public (string, string) Solve(PuzzleInput input)
    {
        var part1 = Part1(input.Lines);
        var part2 = Part2(input.Lines);
        return (part1, part2);
    }

    private static string Part1(string[] input)
    {
        var program = input[0];
        var pattern = "roygbv"; // Repeats forever.
        var total = 0;

        for (var i = 0; i < program.Length; i++)
        {
            var target = program[i];
            var currentPos = total % pattern.Length;
            var steps = 1;

            while (true)
            {
                // Advance steps until we hit the target.
                if (pattern[(currentPos + steps) % pattern.Length] == target)
                {
                    break;
                }

                steps++;
            }

            total += steps;
        }

        return total.ToString();
    }

    private static string Part2(string[] input)
    {
        var program = input[0];
        var pattern = "roygbv"; // Repeats forever.
        var total = 0;
        // program = "roygbvroygbvroygbv";

        var dict = new Dictionary<char, int>();
        foreach (var c in program)
        {
            dict.TryAdd(c, 0);
            dict[c] += 1;
        }

        var buffer = new char[program.Length];
        buffer[0] = 'r';
        dict[buffer[0]] = dict[buffer[0]] - 1;

        for (var i = 0; i < buffer.Length - 1; i++)
        {
            var currentColor = buffer[i];
            var posInPattern = pattern.IndexOf(currentColor);
            buffer[i + 1] = GetNextBestAvailableColor(pattern, posInPattern, dict);
        }

        program = new string(buffer);

        for (var i = 0; i < program.Length; i++)
        {
            var target = program[i];
            var currentPos = total % pattern.Length;
            var steps = 1;

            while (true)
            {
                // Advance steps until we hit the target.
                if (pattern[(currentPos + steps) % pattern.Length] == target)
                {
                    break;
                }

                steps++;
            }

            total += steps;
        }

        return total.ToString();
    }

    private static char GetNextBestAvailableColor(string pattern, int pos, Dictionary<char, int> pool)
    {
        var best = (pos + pattern.Length) % pattern.Length;

        for (var i = 0; i < pattern.Length; i++)
        {
            var target = pattern[best];
            pool.TryGetValue(target, out var available);

            if (available > 0)
            {
                pool[target] = available - 1;
                return pattern[best];
            }

            best--;
            if (best < 0)
            {
                best = pattern.Length + best;
            }
        }

        return pattern[best];
    }
}

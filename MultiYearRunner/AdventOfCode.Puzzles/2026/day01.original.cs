using System.Runtime.InteropServices;
using System.Transactions;

namespace AdventOfCode.Puzzles._2026;

[Puzzle(2026, 01, CodeType.Original)]
public class Day_01_Original : IPuzzle
{
    public (string, string) Solve(PuzzleInput input)
    {
        var part1 = Part1(input.Lines);
        var part2 = Part2(input.Lines);
        return (part1, part2);
    }

    public static string Part1(string[] input)
    {
        return input
        .CountBy(x => x)
        .OrderByDescending(x => x.Value)
        .Take(3)
        .Select(x => int.Parse(x.Key))
        .Aggregate((x, y) => x * y)
        .ToString();
    }

    public static string Part2(string[] input)
    {
        return input
        .CountBy(x => x)
        .OrderBy(x => x.Value)
        .Take(3)
        .Select(x => int.Parse(x.Key))
        .Aggregate((x, y) => x * y)
        .ToString();
    }
}

# .NET Advent of Code runner

This runner supports multiple years and implementation variants. It discovers puzzles through `[Puzzle]` attributes in registered year assemblies. The current projects require the .NET 11 SDK.

## Add a day

Run this command from `MultiYearRunner`:

```powershell
.\new-day.ps1
```

The script selects the current year and the day after the highest existing `dayNN.variant.cs` file. A new year starts at day 1. You can also choose the day and year explicitly:

```powershell
.\new-day.ps1 -Year 2026 -Day 2
```

The script creates `AdventOfCode.Puzzles\2026\day02.original.cs`. Existing puzzle files are never overwritten. Use `-WhatIf` to preview without writing. You can invoke the script from another directory; it resolves project paths relative to its own location and preserves your working directory.

The generated class implements `IPuzzle`. Its `Solve` method calls private `Part1` and `Part2` methods that return strings:

```csharp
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
        throw new NotSupportedException("Implement part 1");
    }

    private static string Part2(string[] input)
    {
        throw new NotSupportedException("Implement part 2");
    }
}
```

Replace each exception with the corresponding solution. The starter compiles but does not report placeholder answers.

For an existing year, the `[Puzzle]` attribute is enough for discovery. For a new year, the script also creates its project, adds the runner's project reference, registers the year's assembly in `PuzzleRunner.cs`, and adds the project to `AdventOfCode.slnx`. The first generated puzzle anchors assembly registration, even if you start with a day other than day 1. The script restores the existing registration files if setup fails.

Scaffolding does not download inputs or read your session cookie. There is no daily configuration to advance.

## Run a puzzle

Run from `MultiYearRunner` so input caching and optional configuration use this directory:

```powershell
dotnet run --configuration Release --project .\AdventOfCode.Runner -- -y 2026 -d 2 -o
```

With no selectors, the runner prompts for a year and days. Use `-f` instead of `-o` to select a Fastest implementation.

Inputs use `Inputs\2026\day02.input.txt`, shared with the sibling Rust runner. Cached inputs require no download. For uncached inputs, set the `sessionId` environment variable to the value of your Advent of Code `session` cookie. Keep the cookie out of source control. The runner downloads the input after the puzzle releases.

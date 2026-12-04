namespace AdventOfCode.Puzzles._2026;

[Puzzle(2026, 03, CodeType.Original)]
public sealed class Day_03_Original : IPuzzle
{
    public (string, string) Solve(PuzzleInput input)
    {
        var part1 = Part1(input.Lines);
        var part2 = Part2(input.Lines);
        return (part1, part2);
    }

    private static string Part1(string[] input)
    {
        var result = 0;
        var grid = GetGrid(input);

        for (var row = 0; row < grid.Length; row++)
        {
            for (var col = 0; col < grid[row].Length; col++)
            {
                var symbol = grid[row][col];
                if (symbol != '#')
                {
                    continue;
                }

                result += CountSquares(grid, row, col);
            }
        }

        return result.ToString();
    }

    private static int CountSquares(char[][] grid, int row, int col)
    {
        var result = 0;

        // Algorithm: pin the left pointer to the current row and column.
        // Move the right pointer from left + 1 up until it finds an occupied cell.
        // Note the distance. Look down that many cells. If the cell is occupied,
        // look left from _that_ cell the same distance. If occupied, we have
        // found a square. Now advance the right pointer again and repeat until
        // we have reached the end of the row. Return the count.
        var lp = col;
        var rp = lp;

        while (true)
        {
            rp++;

            if (rp == grid[row].Length)
            {
                break;
            }

            if (grid[row][rp] != '#')
            {
                continue;
            }

            // Found a candidate.
            var len = rp - lp;

            // Look down:
            var downRow = row + len;
            var downCol = rp;
            if (downRow >= grid.Length || downCol > grid[row].Length)
            {
                continue;
            }

            var downChar = grid[downRow][downCol];
            if (downChar != '#')
            {
                continue;
            }

            // Look left
            var leftRow = downRow;
            var leftCol = downCol - len;
            if (leftRow > grid.Length || leftCol < 0)
            {
                continue;
            }

            var leftChar = grid[leftRow][leftCol];

            if (leftChar == '#')
            {
                result++;
            }
        }

        return result;
    }

    private static string Part2(string[] input)
    {
        var trees = new HashSet<(int, int)>();
        var grid = GetGrid(input);

        for (var i = 0; i < grid.Length; i++)
        {
            for (var j = 0; j < grid[i].Length; j++)
            {
                if (grid[i][j] == '#')
                {
                    trees.Add((i, j));
                }
            }
        }

        // We have all trees in the grid in a HashSet for convenient lookup.
        // Algorithm: For every two trees, draw a line between them. This is done
        // by computing the 'displacement vector' between the row and column of each.
        // This vector is represnted by a row delta and a column delta.
        // Next rotate that vector 90 degrees clockwise - the rotated row delta is
        // the the column delta. The rotated column delta is the negation
        // of the row delta. Add those deltas to the first corner to find the second corner.
        // Repeat to find the third corner.
        var result = 0;

        foreach (var treeA in trees)
        {
            foreach (var treeB in trees)
            {
                if (treeA == treeB)
                {
                    continue;
                }

                var rowDiff = treeB.Item1 - treeA.Item1;
                var colDiff = treeB.Item2 - treeA.Item2;

                // Rotate 90 degrees
                var rotatedRowDiff = colDiff;
                var rotatedColDiff = -rowDiff;
                var treeC = (treeB.Item1 + rotatedRowDiff, treeB.Item2 + rotatedColDiff);

                // Rotate another 90 degrees
                var rotatedRowDiff2 = rotatedColDiff;
                var rotatedColDiff2 = -rotatedRowDiff;

                var treeD = (treeC.Item1 + rotatedRowDiff2, treeC.Item2 + rotatedColDiff2);

                if (trees.Contains(treeC) && trees.Contains(treeD))
                {
                    result++;
                }
            }
        }

        result /= 4;

        return result.ToString();
    }

    private static char[][] GetGrid(string[] input)
    {
        var result = new char[input.Length][];
        for (var i = 0; i < input.Length; i++)
        {
            result[i] = new char[input[i].Length];

            for (var j = 0; j < input[i].Length; j++)
            {
                result[i][j] = input[i][j];
            }
        }

        return result;
    }
}

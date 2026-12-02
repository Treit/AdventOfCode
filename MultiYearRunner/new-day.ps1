[CmdletBinding(SupportsShouldProcess)]
param(
    [Parameter(Position = 0)]
    [ValidateRange(1, 25)]
    [int]$Day = 1,

    [ValidateRange(2015, 9999)]
    [int]$Year = (Get-Date).Year
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$puzzlesDirectory = Join-Path $PSScriptRoot 'AdventOfCode.Puzzles'
$yearDirectory = Join-Path $puzzlesDirectory "$Year"
$yearProjectPath = Join-Path $yearDirectory "AdventOfCode.Puzzles.$Year.csproj"
$runnerDirectory = Join-Path $PSScriptRoot 'AdventOfCode.Runner'
$runnerProjectPath = Join-Path $runnerDirectory 'AdventOfCode.Runner.csproj'
$runnerSourcePath = Join-Path $runnerDirectory 'PuzzleRunner.cs'
$solutionPath = Join-Path $PSScriptRoot 'AdventOfCode.slnx'

foreach ($path in @($runnerProjectPath, $runnerSourcePath, $solutionPath, (Join-Path $PSScriptRoot 'AdventOfCode.Common' 'AdventOfCode.Common.csproj'))) {
    if (!(Test-Path -LiteralPath $path -PathType Leaf)) {
        throw "Cannot find a required runner file: $path."
    }
}

if (!(Test-Path -LiteralPath $yearDirectory -PathType Container) -and (Test-Path -LiteralPath $yearDirectory)) {
    throw "The year path is not a directory: $yearDirectory."
}

if (!$PSBoundParameters.ContainsKey('Day')) {
    $days = @(
        if (Test-Path -LiteralPath $yearDirectory) {
            Get-ChildItem -LiteralPath $yearDirectory -Filter 'day*.cs' -File |
                Where-Object BaseName -Match '^day\d{2}\.[^.]+$' |
                ForEach-Object { [int]$_.BaseName.Substring(3, 2) }
        }
    )
    $nextDay = if ($days.Count -eq 0) { 1 } else { ($days | Measure-Object -Maximum).Maximum + 1 }

    if ($nextDay -gt 25) {
        throw "Year $Year already has day 25. Specify a different -Year or an unused -Day."
    }

    $Day = $nextDay
}

$dayDigits = '{0:d2}' -f $Day
$puzzlePath = Join-Path $yearDirectory "day$dayDigits.original.cs"

if (Test-Path -LiteralPath $puzzlePath) {
    throw "Puzzle already exists: $puzzlePath. No files were changed."
}

$runnerContent = [IO.File]::ReadAllText($runnerSourcePath)
$newline = if ($runnerContent.Contains("`r`n")) { "`r`n" } else { "`n" }
$runnerProject = [xml][IO.File]::ReadAllText($runnerProjectPath)
$solution = [xml][IO.File]::ReadAllText($solutionPath)
$relativeProject = "AdventOfCode.Puzzles/$Year/AdventOfCode.Puzzles.$Year.csproj"
$hasReference = @(
    $runnerProject.SelectNodes('/Project/ItemGroup/ProjectReference') |
        Where-Object { $_.GetAttribute('Include').Replace('\', '/') -eq "../$relativeProject" }
).Count -gt 0
$hasSolutionProject = @(
    $solution.SelectNodes('/Solution//Project') |
        Where-Object { $_.GetAttribute('Path').Replace('\', '/') -eq $relativeProject }
).Count -gt 0
$hasAssembly = $runnerContent -match "\bAssembly\s*\.\s*GetAssembly\s*\(\s*typeof\s*\(\s*Puzzles\._$Year\."
$newRunnerContent = $runnerContent

if (!$hasAssembly) {
    $registries = [regex]::Matches(
        $runnerContent,
        '(?ms)^(?<indent>[ \t]*)private\s+static\s+readonly\s+Assembly\[\]\s+s_assemblies\s*=\s*\[(?<entries>.*?)^(?<closing>\k<indent>\];)[ \t]*\r?$'
    )

    if ($registries.Count -ne 1) {
        throw "Cannot locate exactly one s_assemblies array in $runnerSourcePath. No files were changed."
    }

    $registry = $registries[0]
    $entries = $registry.Groups['entries'].Value

    if ($entries.Trim().Length -gt 0 -and !$entries.TrimEnd().EndsWith(',')) {
        throw 'The last s_assemblies entry must end with a comma. No files were changed.'
    }

    $indent = $registry.Groups['indent'].Value
    $entry = "$indent    Assembly.GetAssembly(typeof(Puzzles._${Year}.Day_${dayDigits}_Original))!,$newline"
    $newRunnerContent = $runnerContent.Insert($registry.Groups['closing'].Index, $entry)
}

$starter = @"
namespace AdventOfCode.Puzzles._$Year;

[Puzzle($Year, $dayDigits, CodeType.Original)]
public sealed class Day_${dayDigits}_Original : IPuzzle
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
"@ -replace '\r?\n', $newline
$newFiles = [ordered]@{}

if (!(Test-Path -LiteralPath $yearProjectPath)) {
    $project = @"
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <RootNamespace>AdventOfCode.Puzzles._$Year</RootNamespace>
  </PropertyGroup>

  <ItemGroup>
    <ProjectReference Include="..\..\AdventOfCode.Common\AdventOfCode.Common.csproj" />
  </ItemGroup>

  <ItemGroup>
    <PackageReference Include="SuperLinq" />
  </ItemGroup>
</Project>
"@ -replace '\r?\n', $newline
    $newFiles[$yearProjectPath] = "$project$newline"
}

$newFiles[$puzzlePath] = "$starter$newline"

if (!$PSCmdlet.ShouldProcess($puzzlePath, "Create and register $Year day $Day")) {
    return
}

$dotnet = if (!$hasReference -or !$hasSolutionProject) { (Get-Command dotnet -CommandType Application).Source } else { $null }
$originals = [ordered]@{}

foreach ($path in @($runnerProjectPath, $runnerSourcePath, $solutionPath)) {
    $originals[$path] = [IO.File]::ReadAllBytes($path)
}

$createdYear = !(Test-Path -LiteralPath $yearDirectory)
$createdFiles = [Collections.Generic.List[string]]::new()
$encoding = [Text.UTF8Encoding]::new($false)

try {
    [IO.Directory]::CreateDirectory($yearDirectory) | Out-Null

    foreach ($path in $newFiles.Keys) {
        $stream = [IO.File]::Open($path, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::None)
        $createdFiles.Add($path)

        try {
            $bytes = $encoding.GetBytes($newFiles[$path])
            $stream.Write($bytes, 0, $bytes.Length)
        }
        finally {
            $stream.Dispose()
        }
    }

    if (!$hasAssembly) {
        $temporaryPath = Join-Path $runnerDirectory ([IO.Path]::GetRandomFileName())

        try {
            [IO.File]::WriteAllText($temporaryPath, $newRunnerContent, $encoding)
            [IO.File]::Move($temporaryPath, $runnerSourcePath, $true)
        }
        finally {
            [IO.File]::Delete($temporaryPath)
        }
    }

    if (!$hasReference -or !$hasSolutionProject) {
        Push-Location -LiteralPath $PSScriptRoot

        try {
            if (!$hasReference) {
                & $dotnet add $runnerProjectPath reference $yearProjectPath | Out-Host

                if ($LASTEXITCODE -ne 0) {
                    throw "dotnet add reference failed with exit code $LASTEXITCODE."
                }
            }

            if (!$hasSolutionProject) {
                & $dotnet sln $solutionPath add $yearProjectPath --in-root | Out-Host

                if ($LASTEXITCODE -ne 0) {
                    throw "dotnet sln add failed with exit code $LASTEXITCODE."
                }
            }
        }
        finally {
            Pop-Location
        }
    }
}
catch {
    $failure = $_

    foreach ($path in $originals.Keys) {
        $current = [Convert]::ToBase64String([IO.File]::ReadAllBytes($path))

        if ($current -cne [Convert]::ToBase64String($originals[$path])) {
            [IO.File]::WriteAllBytes($path, $originals[$path])
        }
    }

    foreach ($path in $createdFiles) {
        [IO.File]::Delete($path)
    }

    if ($createdYear -and [IO.Directory]::Exists($yearDirectory) -and [IO.Directory]::GetFileSystemEntries($yearDirectory).Length -eq 0) {
        [IO.Directory]::Delete($yearDirectory)
    }

    throw $failure
}

Write-Host "Created $puzzlePath and registered $Year day $Day."
Write-Host "From `"$PSScriptRoot`", run:"
Write-Host "dotnet run --configuration Release --project $(Join-Path '.' 'AdventOfCode.Runner') -- -y $Year -d $Day -o"

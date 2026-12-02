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

function Add-ModuleDeclaration {
    param([string]$Content, [string]$Module, [string]$Newline)

    if ($Content -match "(?m)^\s*pub\s+mod\s+$([regex]::Escape($Module))\s*;") {
        return $Content
    }

    $declaration = "pub mod $Module;$Newline"

    if ($Content.Length -eq 0) {
        return $declaration
    }

    $modules = [regex]::Matches($Content, '(?m)^pub mod (?<name>y\d{4}|day\d{2});[ \t]*(?:\r?\n|$)')
    $next = $modules | Where-Object { $_.Groups['name'].Value -gt $Module } | Select-Object -First 1

    if ($next) {
        return $Content.Insert($next.Index, $declaration)
    }

    if ($modules.Count -gt 0) {
        $position = $modules[-1].Index + $modules[-1].Length
        $separator = if ($Content[$position - 1] -eq "`n") { '' } else { $Newline }
        return $Content.Insert($position, "$separator$declaration")
    }

    return "$declaration$Newline$Content"
}

$puzzlesDirectory = Join-Path $PSScriptRoot 'src' 'puzzles'
$registryPath = Join-Path $puzzlesDirectory 'mod.rs'
$yearDirectory = Join-Path $puzzlesDirectory "y$Year"
$yearModulePath = Join-Path $yearDirectory 'mod.rs'

if (!(Test-Path -LiteralPath $registryPath -PathType Leaf)) {
    throw "Cannot find the puzzle registry at $registryPath."
}

if (!(Test-Path -LiteralPath $yearDirectory -PathType Container) -and (Test-Path -LiteralPath $yearDirectory)) {
    throw "The year path is not a directory: $yearDirectory."
}

if (!$PSBoundParameters.ContainsKey('Day')) {
    $days = @(
        if (Test-Path -LiteralPath $yearDirectory) {
            Get-ChildItem -LiteralPath $yearDirectory -Filter 'day??.rs' -File |
                Where-Object BaseName -Match '^day\d{2}$' |
                ForEach-Object { [int]$_.BaseName.Substring(3) }
        }
    )
    $nextDay = if ($days.Count -eq 0) { 1 } else { ($days | Measure-Object -Maximum).Maximum + 1 }

    if ($nextDay -gt 25) {
        throw "Year $Year already has day 25. Specify a different -Year or an unused -Day."
    }

    $Day = $nextDay
}

$dayName = 'day{0:d2}' -f $Day
$puzzlePath = Join-Path $yearDirectory "$dayName.rs"

if (Test-Path -LiteralPath $puzzlePath) {
    throw "Puzzle already exists: $puzzlePath. No files were changed."
}

$registryContent = [IO.File]::ReadAllText($registryPath)
$newline = if ($registryContent.Contains("`r`n")) { "`r`n" } else { "`n" }
$registries = [regex]::Matches(
    $registryContent,
    '(?ms)^pub static REGISTRY\s*:\s*&\[Puzzle\]\s*=\s*&\[(?<entries>.*?)^(?<closing>\];)[ \t]*\r?$'
)

if ($registries.Count -ne 1) {
    throw "Cannot locate exactly one REGISTRY array in $registryPath. No files were changed."
}

$registry = $registries[0]
$entries = $registry.Groups['entries'].Value

foreach ($entry in [regex]::Matches($entries, '(?s)\bPuzzle\s*\{[^{}]*\}')) {
    if ($entry.Value -match "\byear\s*:\s*$Year\s*," -and
        $entry.Value -match "\bday\s*:\s*$Day\s*," -and
        $entry.Value -match '\bvariant\s*:\s*Variant::Original\b') {
        throw "An Original implementation for $Year day $Day is already registered. No files were changed."
    }
}

if ($entries.Trim().Length -gt 0 -and !$entries.TrimEnd().EndsWith(',')) {
    throw 'The last REGISTRY entry must end with a comma. No files were changed.'
}

$yearContent = if (Test-Path -LiteralPath $yearModulePath) { [IO.File]::ReadAllText($yearModulePath) } else { '' }
$yearNewline = if ($yearContent.Contains("`r`n")) { "`r`n" } elseif ($yearContent.Contains("`n")) { "`n" } else { $newline }
$newYearContent = Add-ModuleDeclaration $yearContent $dayName $yearNewline
$entry = @"
    Puzzle {
        year: $Year,
        day: $Day,
        variant: Variant::Original,
        solve: y${Year}::${dayName}::original,
    },
"@ -replace '\r?\n', $newline
$separator = if ($registryContent[$registry.Groups['closing'].Index - 1] -eq "`n") { '' } else { $newline }
$newRegistryContent = $registryContent.Insert($registry.Groups['closing'].Index, "$separator$entry$newline")
$newRegistryContent = Add-ModuleDeclaration $newRegistryContent "y$Year" $newline
$starter = @"
use anyhow::Result;

use crate::Answers;
use crate::input::PuzzleInput;

pub fn original(input: &PuzzleInput) -> Result<Answers> {
    let part_one = part1(input);
    let part_two = part2(input);

    Ok(Answers::new(part_one, part_two))
}

fn part1(_input: &PuzzleInput) -> String {
    todo!("Implement part 1")
}

fn part2(_input: &PuzzleInput) -> String {
    todo!("Implement part 2")
}
"@ -replace '\r?\n', $newline

if (!$PSCmdlet.ShouldProcess($puzzlePath, "Create and register $Year day $Day")) {
    return
}

$originals = [ordered]@{}
$updates = [ordered]@{
    $yearModulePath = $newYearContent
    $registryPath = $newRegistryContent
}

foreach ($path in $updates.Keys) {
    $originals[$path] = if (Test-Path -LiteralPath $path) { [IO.File]::ReadAllBytes($path) } else { $null }
}

$createdYear = !(Test-Path -LiteralPath $yearDirectory)
$createdPuzzle = $false
$written = [Collections.Generic.List[string]]::new()
$encoding = [Text.UTF8Encoding]::new($false)

try {
    [IO.Directory]::CreateDirectory($yearDirectory) | Out-Null
    $stream = [IO.File]::Open($puzzlePath, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::None)
    $createdPuzzle = $true

    try {
        $bytes = $encoding.GetBytes("$starter$newline")
        $stream.Write($bytes, 0, $bytes.Length)
    }
    finally {
        $stream.Dispose()
    }

    foreach ($path in $updates.Keys) {
        $temporaryPath = Join-Path ([IO.Path]::GetDirectoryName($path)) ([IO.Path]::GetRandomFileName())

        try {
            [IO.File]::WriteAllText($temporaryPath, $updates[$path], $encoding)
            [IO.File]::Move($temporaryPath, $path, $true)
            $written.Add($path)
        }
        finally {
            [IO.File]::Delete($temporaryPath)
        }
    }
}
catch {
    $failure = $_

    foreach ($path in $written) {
        if ($null -eq $originals[$path]) {
            [IO.File]::Delete($path)
        }
        else {
            [IO.File]::WriteAllBytes($path, $originals[$path])
        }
    }

    if ($createdPuzzle) {
        [IO.File]::Delete($puzzlePath)
    }

    if ($createdYear -and [IO.Directory]::Exists($yearDirectory) -and [IO.Directory]::GetFileSystemEntries($yearDirectory).Length -eq 0) {
        [IO.Directory]::Delete($yearDirectory)
    }

    throw $failure
}

Write-Host "Created $puzzlePath and registered $Year day $Day."
Write-Host "Run: cargo run --release --manifest-path `"$PSScriptRoot$([IO.Path]::DirectorySeparatorChar)Cargo.toml`" -- -y $Year -d $Day -o"

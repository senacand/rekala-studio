# SPDX-License-Identifier: MPL-2.0
# Cheap source-only check. Parse command examples without executing them.
# These pages use inline Markdown links and unique headings. Build evidence
# under work/ and dist/ is deliberately outside this check.
$ErrorActionPreference = 'Stop'
$root = [IO.Path]::GetFullPath((Split-Path -Parent $PSScriptRoot))
$files = @(
    'AGENTS.md', 'README.md', 'NOTICE.md', 'docs/architecture.md', 'docs/design-system.md',
    'docs/releases.md', 'docs/build-0.10.0.md', 'docs/release-review.md', 'tools/media/README.md',
    'docs/parity.md', 'crates/rekala-ui/icons/README.md', 'tools/linux/README.md'
)
$files += @(Get-ChildItem -LiteralPath (Join-Path $root '.agents') -Filter '*.md' -File -Recurse |
    ForEach-Object { $_.FullName.Substring($root.Length + 1) })

$links = 0
$examples = 0
$headings = @{}
$fences = '(?ms)^```(?<language>[\w-]*)[ \t]*\r?\n(?<code>.*?)^```[ \t]*\r?$'
foreach ($name in $files) {
    $source = Join-Path $root $name
    $content = [IO.File]::ReadAllText($source)
    foreach ($block in [regex]::Matches($content, $fences)) {
        if ($block.Groups['language'].Value -notin 'powershell', 'pwsh') { continue }
        $errors = $null
        $tokens = $null
        $null = [System.Management.Automation.Language.Parser]::ParseInput(
            $block.Groups['code'].Value, [ref]$tokens, [ref]$errors)
        if ($errors.Count) { throw "$name has a broken PowerShell example. $($errors[0])" }
        $examples++
    }

    $prose = $content -creplace $fences, ''
    foreach ($match in [regex]::Matches($prose, '\]\((?<href>[^)\s]+)\)')) {
        $href = $match.Groups['href'].Value
        if ($href -match '^(https?://|mailto:)') { continue }
        $path, $anchor = $href -split '#', 2
        $target = $source
        if ($path) {
            $path = [Uri]::UnescapeDataString($path)
            $target = [IO.Path]::GetFullPath([IO.Path]::Combine([IO.Path]::GetDirectoryName($source), $path))
        }
        if (!$target.StartsWith($root + '\', [StringComparison]::OrdinalIgnoreCase) -or
            !(Test-Path -LiteralPath $target)) {
            throw "$name points to a missing or external path. $href"
        }
        if ($anchor -and $target.EndsWith('.md')) {
            if (!$headings.ContainsKey($target)) {
                $page = [IO.File]::ReadAllText($target) -creplace $fences, ''
                $headings[$target] = @(foreach ($h in [regex]::Matches($page, '(?m)^#{1,6} +(.+)$')) {
                    $h.Groups[1].Value.Trim().ToLowerInvariant() -replace '[^\w -]', '' -replace ' ', '-'
                })
            }
            if ([Uri]::UnescapeDataString($anchor) -cnotin $headings[$target]) {
                throw "$name points to a missing heading. $href"
            }
        }
        $links++
    }
}
Write-Host "Checked $($files.Count) contributor pages, $links local links and $examples PowerShell examples."

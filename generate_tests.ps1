<#
.SYNOPSIS
    Automates test audio asset generation for the 'vutils' crate.
.DESCRIPTION
    Detects system culture/language environments, creates structured folders 
    under tests/, and generates 15 unique WAV audio files for each language.
.NOTES
    Copyright (c) 2026 Saulo Henrique.
#>

# 1. Define the base tests directory
$BaseTestDir = Join-Path (Get-Location) "tests"

# 2. Discover system languages
$SystemCulture = (Get-UICulture).Name.Replace("-", "_").ToLower()
$Languages = @($SystemCulture)

Write-Host "--- Starting 'vutils' Crate Test Asset Generation ---" -ForegroundColor Cyan
Write-Host "Detected active language directory: $SystemCulture" -ForegroundColor Yellow

# Helper function to generate a valid raw PCM WAV file using native .NET
function New-TestAudioFile {
    param (
        [string]$Path,
        [int]$DurationSeconds = 10,
        [int]$SampleRate = 44100,
        [int]$Frequency = 440
    )

    $BinaryWriter = New-Object System.IO.BinaryWriter([System.IO.File]::Open($Path, [System.IO.FileMode]::Create))
    
    # WAV Header Specification Data
    $NumSamples = $SampleRate * $DurationSeconds
    $SubChunk2Size = $NumSamples * 2 # 16-bit = 2 bytes per sample
    $ChunkSize = 36 + $SubChunk2Size

    # RIFF header
    $BinaryWriter.Write([char[]]"RIFF")
    $BinaryWriter.Write([int]$ChunkSize)
    $BinaryWriter.Write([char[]]"WAVE")

    # "fmt " subchunk
    $BinaryWriter.Write([char[]]"fmt ")
    $BinaryWriter.Write([int]16) # Subchunk1Size
    $BinaryWriter.Write([int16]1) # AudioFormat (1 = PCM)
    $BinaryWriter.Write([int16]1) # NumChannels (1 = Mono)
    $BinaryWriter.Write([int]$SampleRate)
    $BinaryWriter.Write([int]($SampleRate * 2)) # ByteRate
    $BinaryWriter.Write([int16]2) # BlockAlign
    $BinaryWriter.Write([int16]16) # BitsPerSample

    # "data" subchunk
    $BinaryWriter.Write([char[]]"data")
    $BinaryWriter.Write([int]$SubChunk2Size)

    # Generate a pure sine wave signal with periodic "silence gaps" for your engine to parse!
    for ($i = 0; $i -lt $NumSamples; $i++) {
        # Create intentional silent gaps every few seconds to test silence detection
        if (($i % ($SampleRate * 4)) -lt ($SampleRate * 1.5)) {
            $SampleValue = [int16]0
        } else {
            $Time = $i / $SampleRate
            $SampleValue = [int16]([Math]::Sin(2 * [Math]::PI * $Frequency * $Time) * [int16]::MaxValue)
        }
        $BinaryWriter.Write([int16]$SampleValue)
    }

    $BinaryWriter.Close()
}

# 3. Iterate over identified system languages and create assets
foreach ($Lang in $Languages) {
    $TargetFolder = Join-Path $BaseTestDir $Lang
    
    if (-not (Test-Path $TargetFolder)) {
        New-Item -ItemType Directory -Path $TargetFolder -Force | Out-Null
        Write-Host "Created directory: tests/$Lang/" -ForegroundColor Green
    }

    Write-Host "Generating 15 audio files for [$Lang]..." -ForegroundColor Gray

    for ($Num = 1; $Num -le 15; $Num++) {
        $Filename = "test_audio_$(($Num).ToString('00')).wav"
        $FullFilePath = Join-Path $TargetFolder $Filename
        
        $FileFreq = 440 + ($Num * 20)
        
        New-TestAudioFile -Path $FullFilePath -DurationSeconds 10 -Frequency $FileFreq
    }
    
    Write-Host "Successfully populated tests/$Lang/ with 15 samples.`n" -ForegroundColor Green
}

Write-Host "--- Asset Generation Complete ---" -ForegroundColor Cyan
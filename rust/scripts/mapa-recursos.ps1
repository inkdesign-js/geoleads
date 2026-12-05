<#
.SYNOPSIS
  Baixa o estilo, os ícones e as fontes do mapa para dentro do app (rust\app\public\mapa).

.DESCRIPTION
  O mapa usa o estilo "positron" do OpenFreeMap (esquema OpenMapTiles), tingido no app. Aqui o
  estilo é reescrito para pedir os tiles e as fontes ao endereço interno glmapa://, que o app
  atende com o Brasil offline (brasil.pmtiles) e o resto do mundo online. Ícones e as faixas
  latinas das fontes ficam dentro do app; faixas de outros alfabetos vêm online quando preciso.

  Licenças: estilo e ícones OpenMapTiles/OpenFreeMap (BSD-3 e CC-BY 4.0), fontes Noto Sans (OFL),
  dados © OpenStreetMap (ODbL). A atribuição aparece no ícone "i" do mapa.
#>
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$base = 'https://tiles.openfreemap.org'
$dest = Join-Path $PSScriptRoot '..\app\public\mapa'
$dest = [IO.Path]::GetFullPath($dest)
New-Item -ItemType Directory -Force $dest, "$dest\sprites" | Out-Null

function Get-Arquivo($url, $arquivo) {
    curl.exe -sS -L --fail -o $arquivo $url
    if ($LASTEXITCODE -ne 0) { throw "falhou: $url" }
}

# Estilo: tiles e fontes pelo glmapa:// (o app troca o prefixo em tempo de execução), ícones
# de dentro do app, sem a fonte de relevo, que nenhuma camada usa.
$tmp = Join-Path $env:TEMP 'positron-original.json'
Get-Arquivo "$base/styles/positron" $tmp
$estilo = Get-Content $tmp -Raw -Encoding UTF8 | ConvertFrom-Json
$estilo.sources.PSObject.Properties.Remove('ne2_shaded')
$estilo.sources.openmaptiles = [pscustomobject]@{
    type        = 'vector'
    tiles       = @('{glmapa}/tiles/{z}/{x}/{y}.pbf')
    minzoom     = 0
    maxzoom     = 14
    attribution = '<a href="https://openfreemap.org" target="_blank">OpenFreeMap</a> <a href="https://www.openmaptiles.org/" target="_blank">&copy; OpenMapTiles</a> Data from <a href="https://www.openstreetmap.org/copyright" target="_blank">OpenStreetMap</a>'
}
$estilo.glyphs = '{glmapa}/fonts/{fontstack}/{range}.pbf'
$estilo.sprite = '{app}/mapa/sprites/ofm'
$json = $estilo | ConvertTo-Json -Depth 64 -Compress
[IO.File]::WriteAllText("$dest\estilo.json", $json, (New-Object Text.UTF8Encoding $false))

# Ícones (1x e 2x).
$sprite = ([string](Get-Content $tmp -Raw | ConvertFrom-Json).sprite)
foreach ($s in '', '@2x') {
    Get-Arquivo "$sprite$s.json" "$dest\sprites\ofm$s.json"
    Get-Arquivo "$sprite$s.png" "$dest\sprites\ofm$s.png"
}

# Fontes: as faixas do alfabeto latino (português e nomes de lugares da América do Sul).
$faixas = '0-255', '256-511', '512-767', '768-1023', '7680-7935', '8192-8447'
foreach ($f in 'Noto Sans Regular', 'Noto Sans Italic', 'Noto Sans Bold') {
    New-Item -ItemType Directory -Force "$dest\fonts\$f" | Out-Null
    foreach ($r in $faixas) {
        Get-Arquivo "$base/fonts/$([uri]::EscapeDataString($f))/$r.pbf" "$dest\fonts\$f\$r.pbf"
    }
}
$total = (Get-ChildItem $dest -Recurse -File | Measure-Object Length -Sum).Sum
Write-Host ("Recursos do mapa em {0} ({1:N0} KB)" -f $dest, ($total / 1KB))

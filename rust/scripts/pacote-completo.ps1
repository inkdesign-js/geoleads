<#
.SYNOPSIS
  Monta o pacote completo do GeoLeads Pro 2: o instalador e, ao lado dele, a pasta "pacotes"
  com os modelos da IA, o llama.cpp e o Chromium. Quem instala por este pacote não baixa nada.

.DESCRIPTION
  O instalador do NSIS não passa de 2 GB e só os modelos têm 2,2 GB; por isso eles vão numa
  pasta ao lado do setup.exe, e o instalador os copia para a pasta de dados do app
  (crates\gl-app\windows\hooks.nsh). Cada arquivo é conferido pelo SHA-256 antes de entrar.

  Isto monta um pacote para teste e distribuição interna. A release oficial continua saindo só
  por scripts\release\Invoke-Release.ps1.

.EXAMPLE
  .\scripts\pacote-completo.ps1 -Instalador "C:\gl-build\release\bundle\nsis\GeoLeads Pro_2.0.0-alpha.1_x64-setup.exe" -Saida "D:\GeoLeads Pro 2 completo"
#>
param(
    [Parameter(Mandatory)] [string] $Instalador,
    [Parameter(Mandatory)] [string] $Saida,
    # Onde já existem os .gguf (sem eles aqui, são baixados do Hugging Face).
    [string] $Modelos = "$env:APPDATA\br.com.inkdesign.geoleadspro\modelos",
    # Cache dos downloads entre uma montagem e outra.
    [string] $Cache = "$env:LOCALAPPDATA\geoleads-pacote-cache",
    # Mapa do Brasil offline (gerado com o Planetiler a partir do OpenStreetMap, esquema
    # OpenMapTiles). Sem ele, o pacote sai sem o mapa offline e o app usa o mapa online.
    [string] $Mapa = 'D:\gl-mapa-build\brasil.pmtiles',
    # Também gera um .zip ao lado da pasta (tar do Windows, com suporte a mais de 4 GB).
    [switch] $Zip
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

# Mesmos valores fixos do app (gl-ai\src\models.rs, gl-app\src\llama.rs e navegador.rs).
$arquivos = @(
    @{ Nome = 'd1-2B-Q4_K_M.gguf'; Url = 'https://huggingface.co/LiquidAI/d1-2B-GGUF/resolve/main/d1-2B-Q4_K_M.gguf'; Sha = 'adca5789ad30ae6027e8e936749bb9f19673097492ab26fa1c5b69643ca50b4b'; Destino = 'modelos' },
    @{ Nome = 'LFM3-1.7B-Q4_K_M.gguf'; Url = 'https://huggingface.co/LiquidAI/LFM3-1.7B-GGUF/resolve/main/LFM3-1.7B-Q4_K_M.gguf'; Sha = '3793e1e6e2266919d6e015287221b41100175a98eddaba92e111aed3b05c93c4'; Destino = 'modelos' },
    @{ Nome = 'llama-b12938.zip'; Url = 'https://github.com/ggml-org/llama.cpp/releases/download/b12938/llama-b12938-bin-win-vulkan-x64.zip'; Sha = '81ccef75ae8360da599ab110920739e4eb8155b276825f6e377d87e0e481f94b'; Destino = 'llama\llama-b12938' },
    @{ Nome = 'chromium-1739871.zip'; Url = 'https://storage.googleapis.com/chromium-browser-snapshots/Win_x64/1739871/chrome-win.zip'; Sha = '1f64ba54679753406996d4f67de232fe9eb0f9ded142a172ed66791cdb37895e'; Destino = 'navegador\chromium-1739871' }
)

function Get-Sha([string] $caminho) { (Get-FileHash $caminho -Algorithm SHA256).Hash.ToLower() }

function Get-Verificado($a) {
    # Modelos: usa os que já estão no PC; o resto vem do cache ou da internet.
    $local = Join-Path $Modelos $a.Nome
    if ($a.Destino -eq 'modelos' -and (Test-Path $local) -and (Get-Sha $local) -eq $a.Sha) { return $local }
    New-Item -ItemType Directory -Force $Cache | Out-Null
    $c = Join-Path $Cache $a.Nome
    if (-not ((Test-Path $c) -and (Get-Sha $c) -eq $a.Sha)) {
        Write-Host "Baixando $($a.Nome)..."
        # -sS: sem barra de progresso (no PowerShell 5 ela viraria erro), só erros de verdade.
        curl.exe -sS -L --fail --retry 3 -C - -o $c $a.Url
        if ($LASTEXITCODE -ne 0) { throw "falhou o download de $($a.Nome)" }
    }
    $sha = Get-Sha $c
    if ($sha -ne $a.Sha) { throw "SHA-256 errado em $($a.Nome): $sha" }
    return $c
}

if (-not (Test-Path $Instalador)) { throw "instalador não encontrado: $Instalador" }
$pacotes = Join-Path $Saida 'pacotes'
if (Test-Path $Saida) { Remove-Item -Recurse -Force $Saida }
New-Item -ItemType Directory -Force (Join-Path $pacotes 'modelos'), (Join-Path $pacotes 'llama'), (Join-Path $pacotes 'navegador') | Out-Null

foreach ($a in $arquivos) {
    $origem = Get-Verificado $a
    $destino = Join-Path $pacotes $a.Destino
    if ($a.Nome -like '*.zip') {
        Write-Host "Extraindo $($a.Nome)..."
        $tmp = "$destino.tmp"
        Expand-Archive $origem $tmp -Force
        # O pacote do Chromium traz um executável de testes de 366 MB que o app não usa.
        Get-ChildItem $tmp -Recurse -Filter 'interactive_ui_tests.exe' | Remove-Item -Force
        Move-Item $tmp $destino
    } else {
        Write-Host "Copiando $($a.Nome)..."
        Copy-Item $origem (Join-Path $destino $a.Nome)
    }
}

# Os executáveis que o app inicia (servidor da IA e navegador) também saem assinados, quando há
# certificado configurado (scripts\assinar.ps1): é o que o antivírus vê o app abrir.
if ($env:GEOLEADS_SIGN_CERT_SHA1 -or $env:GEOLEADS_AZURE_DLIB) {
    foreach ($exe in 'llama\llama-b12938\llama-server.exe', 'navegador\chromium-1739871\chrome-win\chrome.exe') {
        & (Join-Path $PSScriptRoot 'assinar.ps1') -Arquivo (Join-Path $pacotes $exe)
    }
}

if ($Mapa -and (Test-Path $Mapa)) {
    Write-Host 'Copiando o mapa do Brasil...'
    New-Item -ItemType Directory -Force (Join-Path $pacotes 'mapa') | Out-Null
    Copy-Item $Mapa (Join-Path $pacotes 'mapa\brasil.pmtiles')
} else {
    Write-Warning "Sem o mapa do Brasil ($Mapa): o pacote sai só com o mapa online."
}

# Licença dos modelos (LFM Open License v1.0): vai junto, como ela exige ao redistribuir.
curl.exe -sL --fail -o (Join-Path $pacotes 'modelos\LICENSE-LFM.txt') 'https://huggingface.co/LiquidAI/d1-2B-GGUF/resolve/main/LICENSE'
if ($LASTEXITCODE -ne 0) { throw 'falhou o download da licença dos modelos' }

Copy-Item $Instalador (Join-Path $Saida (Split-Path $Instalador -Leaf))
@"
GeoLeads Pro 2 - pacote completo

Rode o instalador (.exe) desta pasta, sem tirá-lo daqui: ele instala o app e copia a IA local
(modelos d1-2B e LFM3-1.7B, llama.cpp) e o navegador Chromium que estão em "pacotes".
Depois disso o app não precisa baixar nada.

Licenças: modelos da Liquid AI pela LFM Open License v1.0 (pacotes\modelos\LICENSE-LFM.txt;
uso comercial só para empresas com faturamento anual abaixo de US$ 10 milhões);
llama.cpp (MIT); Chromium (BSD); mapa do Brasil com dados © OpenStreetMap (ODbL) no esquema
© OpenMapTiles (CC-BY 4.0).
"@ | Out-File -Encoding utf8 (Join-Path $Saida 'LEIA-ME.txt')

$total = (Get-ChildItem $Saida -Recurse -File | Measure-Object Length -Sum).Sum
Write-Host ("Pacote pronto em {0} ({1:N2} GB)" -f $Saida, ($total / 1GB))

if ($Zip) {
    $z = "$Saida.zip"
    if (Test-Path $z) { Remove-Item $z }
    Write-Host "Gerando $z..."
    tar.exe -a -c -f $z -C (Split-Path $Saida) (Split-Path $Saida -Leaf)
    if ($LASTEXITCODE -ne 0) { throw 'falhou o .zip' }
    Write-Host ("Zip pronto: {0:N2} GB" -f ((Get-Item $z).Length / 1GB))
}

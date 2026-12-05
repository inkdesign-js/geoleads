<#
.SYNOPSIS
  Assina um executável do GeoLeads Pro 2 (Authenticode). O `tauri build` chama este script para
  o app e para o instalador (bundle.windows.signCommand em crates\gl-app\tauri.conf.json).

.DESCRIPTION
  Sem assinatura, antivírus com detecção por comportamento (como o Kaspersky, "PDM:Trojan.Win32.
  Generic") e o SmartScreen do Windows desconfiam do app: ele abre o Chrome com depuração remota
  para a coleta e sobe processos em segundo plano (llama-server). A assinatura de uma autoridade
  certificadora reconhecida dá identidade e reputação ao arquivo.

  Configuração, por variáveis de ambiente (as mesmas da release do app WPF):
    GEOLEADS_SIGN_CERT_SHA1      impressão digital do certificado no repositório do Windows
                                 (Cert:\CurrentUser\My), ou num token USB do certificado EV
    GEOLEADS_SIGN_TIMESTAMP_URL  servidor de carimbo de tempo (padrão: DigiCert)
    GEOLEADS_SIGNTOOL_PATH       signtool.exe (padrão: o do Windows SDK mais novo)
  Ou, com o Azure Trusted Signing (assinatura na nuvem da Microsoft):
    GEOLEADS_AZURE_DLIB          caminho do Azure.CodeSigning.Dlib.dll
    GEOLEADS_AZURE_METADATA      caminho do metadata.json (endpoint, conta e perfil)

  Sem nada configurado, não assina e só avisa: o build continua (instalador de teste).

  Certificado de desenvolvimento (autoassinado, chave não exportável no repositório do usuário
  do Windows; a parte pública fica em crates\gl-app\windows\geoleads-dev.cer): defina também
  GEOLEADS_SIGN_DEV=1. Ele assina e identifica os arquivos, mas só é confiável nos PCs que
  importarem o .cer; para clientes, use um certificado de autoridade certificadora (OV/EV) ou o
  Azure Artifact Signing.
#>
param([Parameter(Mandatory)] [string] $Arquivo)
$ErrorActionPreference = 'Stop'

$thumb = $env:GEOLEADS_SIGN_CERT_SHA1
$dlib = $env:GEOLEADS_AZURE_DLIB
$meta = $env:GEOLEADS_AZURE_METADATA
if (-not $thumb -and -not ($dlib -and $meta)) {
    Write-Warning "Sem certificado configurado: $([IO.Path]::GetFileName($Arquivo)) sai sem assinatura."
    exit 0
}

$signtool = $env:GEOLEADS_SIGNTOOL_PATH
if (-not $signtool) {
    $signtool = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\signtool.exe" -ErrorAction SilentlyContinue |
        Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName
}
if (-not $signtool -or -not (Test-Path $signtool)) { throw 'signtool.exe não encontrado (instale o Windows SDK ou defina GEOLEADS_SIGNTOOL_PATH).' }
$ts = if ($env:GEOLEADS_SIGN_TIMESTAMP_URL) { $env:GEOLEADS_SIGN_TIMESTAMP_URL } else { 'http://timestamp.digicert.com' }

$parametros = @('sign', '/fd', 'SHA256', '/tr', $ts, '/td', 'SHA256', '/d', 'GeoLeads Pro')
if ($dlib -and $meta) { $parametros += @('/dlib', $dlib, '/dmdf', $meta) } else { $parametros += @('/sha1', $thumb) }
& $signtool @parametros $Arquivo
if ($LASTEXITCODE -ne 0) { throw "signtool falhou ($LASTEXITCODE) em $Arquivo" }

$sig = Get-AuthenticodeSignature -LiteralPath $Arquivo
# Certificado de desenvolvimento (autoassinado, GEOLEADS_SIGN_DEV=1): a assinatura está certa,
# mas a raiz só é confiável nos PCs que importarem windows\geoleads-dev.cer.
$dev = $env:GEOLEADS_SIGN_DEV -eq '1' -and $sig.SignerCertificate -and $sig.SignerCertificate.Thumbprint -eq $thumb
if ($sig.Status -ne 'Valid' -and -not ($dev -and $sig.Status -in 'UnknownError', 'NotTrusted')) {
    throw "Assinatura inválida em ${Arquivo}: $($sig.Status)"
}
Write-Host "Assinado: $([IO.Path]::GetFileName($Arquivo)) por $($sig.SignerCertificate.Subject)"

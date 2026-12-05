; Pacote completo do GeoLeads Pro 2 (veja rust\scripts\pacote-completo.ps1).
;
; O setup.exe vem ao lado de uma pasta "pacotes" com os modelos da IA (d1-2B e LFM3-1.7B),
; o llama.cpp e o Chromium já extraídos. Depois de instalar o app, este trecho copia tudo para
; a pasta de dados do app, e o app não precisa baixar nada. O instalador do NSIS não passa de
; 2 GB e os modelos sozinhos têm 2,2 GB, por isso eles vão numa pasta ao lado e não dentro do
; .exe. Sem a pasta "pacotes" (o instalador simples do CI), nada acontece aqui.

!include "LogicLib.nsh"

; Copia ORIGEM (arquivo ou pasta dentro de "pacotes") para DESTINO, a menos que JA exista.
!macro GL_COPIAR ORIGEM DESTINO JA
  ${If} ${FileExists} "$EXEDIR\pacotes\${ORIGEM}"
  ${AndIfNot} ${FileExists} "${JA}"
    CreateDirectory "${DESTINO}"
    DetailPrint "Copiando ${ORIGEM}..."
    CopyFiles /SILENT "$EXEDIR\pacotes\${ORIGEM}" "${DESTINO}"
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ${If} ${FileExists} "$EXEDIR\pacotes\*.*"
    DetailPrint "Instalando a IA local e o navegador do pacote completo..."
    SetShellVarContext current
    !insertmacro GL_COPIAR "modelos\d1-2B-Q4_K_M.gguf" "$APPDATA\br.com.inkdesign.geoleadspro\modelos" "$APPDATA\br.com.inkdesign.geoleadspro\modelos\d1-2B-Q4_K_M.gguf"
    !insertmacro GL_COPIAR "modelos\LFM3-1.7B-Q4_K_M.gguf" "$APPDATA\br.com.inkdesign.geoleadspro\modelos" "$APPDATA\br.com.inkdesign.geoleadspro\modelos\LFM3-1.7B-Q4_K_M.gguf"
    !insertmacro GL_COPIAR "modelos\LICENSE-LFM.txt" "$APPDATA\br.com.inkdesign.geoleadspro\modelos" "$APPDATA\br.com.inkdesign.geoleadspro\modelos\LICENSE-LFM.txt"
    !insertmacro GL_COPIAR "llama\llama-b12938" "$APPDATA\br.com.inkdesign.geoleadspro\llama" "$APPDATA\br.com.inkdesign.geoleadspro\llama\llama-b12938\llama-server.exe"
    !insertmacro GL_COPIAR "navegador\chromium-1739871" "$APPDATA\br.com.inkdesign.geoleadspro\navegador" "$APPDATA\br.com.inkdesign.geoleadspro\navegador\chromium-1739871\chrome-win\chrome.exe"
    ; Mapa do Brasil offline (o resto do mundo vem online). Sempre copia: um pacote novo traz o
    ; mapa mais recente.
    ${If} ${FileExists} "$EXEDIR\pacotes\mapa\brasil.pmtiles"
      CreateDirectory "$APPDATA\br.com.inkdesign.geoleadspro\mapa"
      DetailPrint "Copiando o mapa do Brasil..."
      CopyFiles /SILENT "$EXEDIR\pacotes\mapa\brasil.pmtiles" "$APPDATA\br.com.inkdesign.geoleadspro\mapa"
    ${EndIf}
  ${EndIf}
!macroend

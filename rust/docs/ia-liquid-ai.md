# GeoLeads Pro + Liquid AI: modelos leves de decisão e escrita

Dec 2, 2026

## Resumo

Vale usar os dois tipos de modelo, cada um no seu papel. O **d1** (modelo de decisão) responde perguntas fechadas sobre cada lead durante a coleta, sem gerar texto. O **LFM3-1.7B** (modelo de texto) escreve rascunhos curtos sob demanda: a primeira mensagem, o roteiro da ligação, o resumo do lead.

Os dois rodam no próprio PC do cliente, com cerca de 1 a 2 GB de memória em 4 bits. Assim os dados dos leads não saem da máquina, e não há custo por chamada de API.

Antes de prometer isso no produto, faltam três respostas. O português não aparece na lista de idiomas que li. A latência em CPU sem placa de vídeo não foi publicada. E a licença só é gratuita para empresas com menos de US$ 10 milhões de receita anual. O plano de teste no fim do documento cobre os três pontos.

## O que o paper traz

O [LFM3 Technical Report](https://arxiv.org/html/2612.00514) apresenta a família LFM3, lançada em 27/10/2026: seis modelos de pesos abertos na faixa de 2B. Dois deles importam para o GeoLeads Pro.

| Modelo | Tamanho | Entrada | Saída | Contexto |
| --- | --- | --- | --- | --- |
| d1-2B | 1,92B | texto, JSON, imagem, vídeo | respostas tipadas com probabilidade | 128K |
| LFM3-1.7B | 1,73B | texto | texto e chamadas de ferramenta | 256K |

**Como o d1 decide.** Ele lê o lead e uma lista de perguntas, e responde tudo numa única passada, sem gerar texto. Cada pergunta é de um de três tipos ([detalhes](https://rits.shanghai.nyu.edu/ai/liquid-ai-open-d1-decision-models/)):

- **sim/não**, com uma probabilidade de 0 a 1;
- **escolha**, com uma probabilidade para cada opção;
- **nota**, numa escala de 2 a 10 níveis, ponderada pela probabilidade.

Fazer três perguntas juntas custa cerca de 1,3 vez o tempo de uma. Na geração anterior (d1-3B), uma pergunta levava 8 ms numa RTX 4090 e 50 ms num Jetson Orin Nano. O d1-2B substitui o d1-3B com um terço menos parâmetros.

**Como o LFM3-1.7B escreve.** O paper o posiciona para agentes locais, chamada de ferramentas e saída estruturada. Ocupa cerca de 1 GB em 4 bits. Num Ryzen AI Max+ 395 com GPU integrada, gera 129,7 tokens por segundo. O próprio model card desaconselha tarefas de raciocínio longo.

**O que não consegui confirmar.** A versão do paper que li corta as seções sobre o d1 e sobre implantação. Não encontrei a lista de idiomas nem números de CPU pura no Windows.

## Onde usar o d1 (decisão)

O d1 entra em toda etapa em que hoje o app usa uma regra fixa, ou em que o usuário precisa revisar lead por lead. Como cada resposta vem com probabilidade, o app decide sozinho acima de um limite, por exemplo 0,9, e pede confirmação abaixo dele.

| Tela | Pergunta para o d1 | Tipo | Ganho para o cliente |
| --- | --- | --- | --- |
| Coleta | Este negócio é do nicho buscado? ("pet shop" que na verdade é clínica veterinária) | sim/não | Menos lixo na lista final |
| Coleta | O site encontrado é do próprio negócio, um agregador (iFood, Doctoralia, Linktree) ou uma rede social? | escolha | Não captura e-mail de terceiros |
| Coleta, com imagem | Pelo print do navegador ao vivo: o site está atual, desatualizado, quebrado ou não existe? | escolha | Revela quem precisa de site novo, um ótimo gancho de venda para agências |
| Lead | Potencial de compra, de 1 a 5, a partir de nota, avaliações, site, Instagram e horário | nota | Score explicável no lugar de pesos fixos |
| Verificação de e-mail | O e-mail é genérico (contato@), de uma pessoa ou de terceiros? | escolha | Complementa a checagem SMTP |
| Base de dados | Estes dois registros são o mesmo negócio? | sim/não | Junção automática de duplicados com segurança |
| Categorias | A categoria do Google corresponde a qual segmento do seu catálogo? | escolha | Segmentos limpos para filtros e planilhas |
| Funil | A resposta no WhatsApp indica interesse, objeção de preço, "depois" ou "não me contate"? | escolha | Move o card no Kanban e respeita opt-out (LGPD) |
| Agenda | Pela anotação da ligação: qual foi o resultado e qual a próxima ação? | escolha | Registro de resultado em um clique |

As perguntas de uma mesma etapa vão juntas numa passada. Na Coleta, por exemplo, as três primeiras linhas viram uma única chamada por lead. Ela roda no bloco "Segundo plano" enquanto as janelas do navegador seguem visíveis para o cliente.

## Onde usar o LFM3-1.7B (escrita)

O modelo de texto deve escrever só a partir de campos que o app já tem, e sempre como rascunho que o usuário aprova. Ele nunca envia nada sozinho e nunca preenche dado factual como CNPJ ou faturamento.

| Tela | O que ele escreve | A partir de |
| --- | --- | --- |
| Automações e Funil | A frase de abertura da mensagem de WhatsApp ou e-mail, dentro do modelo com \[variáveis\] | Nome, bairro, nota, número de avaliações, situação do site |
| Agenda | Roteiro da ligação em três tópicos, e o resumo da reunião com os próximos passos | Ficha do lead e anotações do usuário |
| Lead | Resumo de duas linhas sobre o negócio | Campos coletados e respostas do d1 |
| Base de dados | Filtro a partir de uma frase, como "pet shops em Curitiba sem site e nota acima de 4,5" | Esquema do SQLite, via saída estruturada |
| Paleta de comandos | Comandos em linguagem natural, como "exportar os leads quentes desta semana" | Ações do app, via chamada de ferramenta |
| Planilha | Texto da aba "Resumo" da exportação | Os totais calculados pelo app |

No filtro da Base de dados, o modelo gera um filtro estruturado, e não SQL livre. O app valida esse filtro e roda a consulta só em modo leitura. Assim uma frase mal interpretada nunca apaga ou altera dados.

## Arquitetura no app WPF

&#91;embedded content: arquitetura no app · 2 modelos locais\]

O app sobe o llama.cpp como um processo local (llama-server) e conversa com ele por HTTP, ou usa a biblioteca LLamaSharp dentro do próprio .NET. Os modelos só são baixados quando o usuário liga a IA local em Configurações. A API hospedada do d1 (US$ 0,04 por milhão de tokens de entrada) pode ser uma alternativa para PCs fracos, mas envia os dados para fora e precisa de consentimento explícito.

## Riscos, licença e plano de teste

| Risco | O que sabemos | Como resolver |
| --- | --- | --- |
| Português | O LFM3-1.7B fala 16 idiomas, mas não achei a lista | Medir com leads brasileiros reais antes de decidir |
| Velocidade em CPU | Os números publicados usam GPU | Medir num notebook comum de 8 GB sem placa de vídeo |
| Licença | LFM Open License v1.0: uso comercial grátis abaixo de US$ 10 milhões de receita anual | Confirmar no model card de cada modelo antes de distribuir junto com o app |
| Tamanho do instalador | Cerca de 1 GB por modelo em 4 bits | Baixar os modelos só quando o usuário ativar a IA local |
| Erros de classificação | Os números de acerto são do próprio fabricante | Usar limites de probabilidade e deixar o usuário revisar os casos duvidosos |

O teste cabe em poucos dias, sem mexer no app:

1. Baixar o d1-2B e o LFM3-1.7B em GGUF e rodar com o llama.cpp num PC Windows típico.
2. Separar 200 leads já coletados e marcar à mão as respostas certas das perguntas da Coleta.
3. Medir acerto e tempo por lead do d1, e o tempo dos rascunhos do LFM3-1.7B.
4. Se passar, fazer um piloto com duas funções: o filtro de nicho na Coleta e a leitura de respostas no Funil.
5. Só então desenhar as telas e os ajustes em Configurações.

## Fontes

- [LFM3 Technical Report (arXiv 2612.00514)](https://arxiv.org/html/2612.00514)
- [Liquid AI Launches LFM3 Family of Six Open-Weight 2B-Class Models (Unite.AI)](https://www.unite.ai/liquid-ai-launches-lfm3-family-of-six-open-weight-2b-class-models/)
- [Liquid AI Releases Open-Weight d1 Decision Models for the Edge (NYU Shanghai RITS)](https://rits.shanghai.nyu.edu/ai/liquid-ai-open-d1-decision-models/)
- [Liquid AI d1: AI Models That Decide Instead of Writing (AI2Qatar)](https://ai2qatar.com/en/blog/liquid-ai-d1-decision-models)

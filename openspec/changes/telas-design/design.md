# Design: telas-design

## Context & Constraints
Herda os contratos de `../mvp-gestao-eclesiastica/design.md` (router, `register()`, RBAC, módulos Vue). Design: `docs/11.1.0/design/`.

## Contracts & Data Model
Migration `0004` aditiva (não altera 0001-0003):
- `membros_extra(membro_id, data_nascimento, familia_id, bloqueado_em)`; `familias(id, church_id, nome)`
- `comunicados(id, church_id, titulo, conteudo, imagem_key, estado, publica_em, expira_em, autor_id)`
- `eventos(id, church_id, titulo, descricao, inicio, fim, local, responsavel, estado)`
- `inscricoes(evento_id, membro_id)` chave única
- `auditoria_acoes(id, church_id, actor_user_id, acao, entidade, entidade_id, created_at)`
- `configuracoes(church_id, nome, endereco)`

Todas as tabelas: `STRICT`, `CHECK(length)`, `church_id` onde houver linha própria.

## Cobertura das telas
A = mockup de 25 telas; B = mockup de 18 telas.

| Tela | Origem | Onde |
| --- | --- | --- |
| Login, primeiro acesso/ativação, recuperar senha | A1-3, B1-2 | `acesso` (campos de senha desabilitados) |
| Alterar senha | B6 | `acesso`: tela com campos desabilitados e ação "encerrar sessões" |
| Painel do membro | A4, B3 | `painel` (sem "Pedidos de Oração") |
| Meu perfil, editar perfil | A5, B4-5 | `perfil-membro` |
| Comunicados, detalhe, novo | A6-7, B13-14 | `comunicados` |
| Calendário, detalhe, inscrições | A8-10, B15-16 | `eventos` |
| Painel administrativo | B7 | `painel` |
| Membros: lista, detalhe, novo | B8-10 | PR 1; ganha coluna e aba Família |
| Importar e resultado | A21-22, B11 | PR 1 |
| Aniversariantes | B12 | `painel` |
| EBD classes e chamada | A11, B17-18 | PR 1 |
| Células, escala, financeiro | A12-13, A17 | PR 1 (visão de gestão; sem visão pessoal "Meu financeiro"/"Meus grupos") |
| Usuários, relatórios, auditoria, configurações | A20, A23-25 | `administracao` |
| Patrimônio, pastoral, diaconia, mídia, inventário | A14-16, A18-19 | Fora (Futuro) |

## O que o design não desenha
O sistema precisa destas telas; seguem o padrão visual, sem mockup:
- Novo e editar evento; editar comunicado.
- Classe e matrícula da EBD; folha de chamada; pendências offline.
- Escalas: novo culto, escalar, conflito, ministérios, impressão.
- Células: cadastro, participantes, reunião semanal.
- Financeiro: lançamentos, estorno, comprovante, ofertas EBD, compromissos, fechamento, balancete.
- LGPD: consentimento, exportação, anonimização.
- Importação: conferência das linhas.
- Família: cadastro. Acesso negado, offline, vazio e erro.

## Decisões em aberto (proposta adotada)
| Tema | Proposta |
| --- | --- |
| Senha | Confirmado: campos visíveis e desabilitados |
| E-mail no autoatendimento | Somente leitura |
| "Meu financeiro", "Meus grupos" | Fora: a matriz §5 nega financeiro ao Membro |
| Pedidos de oração | Fora (Pastoral, Futuro) |

## Decisões do grupo 1
### RBAC (ações novas, ordem Admin, Secretaria, Tesouraria, Professor, Líder de célula, Líder de ministério, Membro)
`PerfilProprio` todos (próprio). `FamiliaGerenciar`, `ComunicadoGerenciar`, `EventoGerenciar`, `PainelAdministrativo`,
`AniversarianteVer`: Admin e Secretaria. `ComunicadoConsultar`, `EventoConsultar`: todos. `EventoInscrever`: todos (próprio).
`UsuarioGerenciar`, `AuditoriaVer`, `ConfiguracaoGerenciar`: Admin. `RelatorioVer`: Admin, Secretaria, Tesouraria.

### Acesso
- Nenhuma senha existe na API ou no banco. Campos desabilitados, sem `name` e sem valor.
- Somente Admin convida pessoa com perfil diferente de Membro (evita a Secretaria obter acesso maior).
- Convite em desenvolvimento: mailer simulado; a resposta traz `link_simulado` somente com a feature `dev-auth`.
  O token fica no fragmento da URL. A rota não usa idempotência, para não persistir o token.
- Aceitar o convite cria a sessão na mesma transação. Membro inativo não usa convite.
- `POST /api/auth/link` responde 202 igual para qualquer e-mail, com intervalo mínimo de 5 minutos por pessoa.
- "Entrar com Google" fica desabilitado até a Fase 7. "Lembrar-me" guarda somente o e-mail no aparelho.
- A ativação é bloqueada com envio pendente na Outbox e limpa o cache da pessoa anterior.
- Os usuários fictícios ficam abaixo do formulário e somem quando `dev-users` responde 404.

### Perfil e família
- "Meu perfil" reutiliza a ficha auditada. `PUT /api/perfil` recusa campo extra com 403.
- `membros_extra` guarda nascimento e família. Família sem pessoa é apagada. Anonimização apaga o vínculo.
- O menu "Membros" não aparece com escopo próprio; a rota continua acessível.
- A lista mantém as colunas do PR 1 e ganha "Família" para quem gerencia.
- Busca e sino do topo do mockup ficam fora: não há essas funções.

### Ambiente
- Task 0.2: o hook `pre-commit` é o do repositório principal. `graphify-out/cache` é diretório real (ignorado pelo git);
  a junction gravaria fora do worktree.
- Outro worktree mantém o compose `genova-church-mvp` ativo. Os gates rodaram com o projeto `genova-telas`,
  portas 8788/18081 e sub-rede própria (override fora do repositório).

## Risks & Mitigations
- Empilhada sobre o PR 1: mesclar o PR 1 antes; depois o alvo é `develop`.

## Decisões do grupo 2

### Comunicados
- Datas são datas civis de São Paulo (`YYYY-MM-DD`). A validade é inclusiva. Publicar sem data usa hoje. Comunicado publicado não perde a data.
- Comunicado retirado aceita edição e nova publicação. Publicar comunicado vencido falha.
- Administrador e Secretaria veem todos, com a situação. Os demais veem só publicado e vigente; o resto responde 404.
- Imagem sobe por URL assinada: PNG, JPEG ou WebP, até 2 MB. SVG é recusado, por risco de script.
- A rotina diária apaga imagem órfã com mais de 24h.
- O conteúdo aparece como texto puro. A barra de formatação do mockup B14 fica fora. O campo "Público" mostra só "Toda a igreja".

### Eventos
- Início e fim são hora local de São Paulo (`YYYY-MM-DDTHH:MM`). Fim igual ao início é aceito.
- Publicar parte de rascunho; cancelar parte de publicado. Evento cancelado não aceita edição. Membro não vê rascunho.
- A agenda devolve o mês inteiro, sem paginação (limite de 200). Calendário e lista usam a mesma resposta. "Minhas Inscrições" é paginada.
- Inscrever e cancelar inscrição valem só em evento publicado e não encerrado. Repetir a inscrição não muda nada.

### Geral
- Comunicados (ordem 22) e Eventos (ordem 24) ficam entre Membros e EBD no menu.
- Comunicado no painel depende do grupo 3 (task 3.1).

## Decisões do grupo 3

### Painel
- O painel usa o módulo `inicio`. Quem tem `PainelAdministrativo` vê o painel administrativo (B7); os demais veem o do membro (A4/B3).
- Painel do membro: quatro cartões, próximos eventos, avisos publicados e vigentes (inclusive para quem gerencia) e "Outros módulos". Sem "Pedidos de Oração".
- Contadores: membros ativos, eventos publicados no mês e avisos no ar.
- Tarefas derivadas: comunicados em rascunho, eventos em rascunho, convites sem uso e semana sem aviso. Sem acesso a Usuários, a tarefa de convite leva a Membros.
- Aniversariantes (B12) usam `/aniversariantes`, sem item de menu. 29/02 é comemorado em 01/03 nos anos comuns.
- Os cartões "Sua sessão" e "Situação do sistema" saíram do Início e ficam em Configurações; os mockups não os mostram no Início.

### Auditoria
- Rotas de escrita declaram `audita(acao, entidade)`. O pipeline grava depois da resposta 2xx, sem atomicidade com a operação.
  Falha ao gravar vai para o log (`ERR_AUDITORIA`) e não muda a resposta. Resposta repetida por idempotência não grava de novo.
- Comunicados, eventos, perfil, família e encerramento de sessões continuam gravando na mesma transação da operação.
- Entrada no sistema (`acesso.entrar`) é registrada quando a sessão é criada (convite, link ou `/api/auth/me`).
- O histórico guarda somente autor, código da ação, entidade, identificador e data. A tela traduz o código; o nome do autor vem do cadastro.

### Usuários e permissões
- Usuários são os membros ativos. Convite, bloqueio, liberação, permissão e revogação ficam num diálogo por pessoa.
- Bloqueio grava `membros_extra.bloqueado_em`, apaga sessões e convites e nega autenticação, convite e link.
- O Admin não age sobre o próprio acesso. O último Admin ativo e desbloqueado fica protegido, também na inativação e na anonimização.

### Relatórios e configurações
- Contribuições aparecem somente com `FinanceiroVerLancamentos` (Admin e Tesouraria): total de entradas do mês por fundo, sem contribuinte.
  A Secretaria não vê contribuições.
- "Exportar PDF" usa a impressão do navegador.
- Todos consultam Configurações; somente o Admin grava nome e endereço da igreja.
- O tema (claro, escuro, automático) é do aparelho (`localStorage`). O padrão é automático. A impressão fica clara; o alto contraste prevalece.
- Ordem no menu: Importação (70), Usuários (71), Relatórios (72), Auditoria (74), Configurações (76).

### Ambiente
- Os gates deste grupo usaram o projeto compose `genova-church-mvp`, que pertence a este worktree.
- O E2E que simula falha de rede com `page.route` na importação bloqueia o Service Worker (`serviceWorkers: 'block'`). O worker assume a página em momento variável e a requisição pode escapar da interceptação.
- O menu lateral tem 15 itens para o Administrador. O espaço entre itens passa a 2 px (alvo de toque continua em 44 px) e o menu rola quando a janela é baixa, para "Sair" continuar alcançável.

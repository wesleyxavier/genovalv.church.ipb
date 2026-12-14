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

## Risks & Mitigations
- Empilhada sobre o PR 1: mesclar o PR 1 antes; depois o alvo é `develop`.

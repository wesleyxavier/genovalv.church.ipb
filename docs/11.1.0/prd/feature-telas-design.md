# PRD — Genova Church: telas do design

> **Tipo:** PRD de feature · **Versão:** 11.1.0 · **Data:** 2026-12-14 · **Status:** Implementado para execução local; aguardando aprovação para PR
> **Base:** [PRD v11.0](../../11.0.0/prd/genova-church.md) (continua valendo)
> **Design:** [mockup A](../design/mockup-a-25-telas.png) · [mockup B](../design/mockup-b-18-telas.png)
> **Entrega:** [evidências](../evidencias/README.md) · [quality gates](../evidencias/quality-gates.md)

## 1. Resumo
O design tem telas que o PRD v11.0 não pede. Este adendo inclui no escopo as telas não marcadas como "Futuro".

## 2. Escopo
- **Essencial:** telas de acesso, meu perfil e família, comunicados, eventos e inscrições, painel, aniversariantes, usuários, auditoria, relatórios, configurações.
- **Fora:** Patrimônio, Pastoral, Diaconia, Louvor avançado, Mídia, Inventário, pedidos de oração.

## 3. Regras
- O acesso não usa senha (PRD v11 §4.1): link por e-mail ou Google. Os campos de senha do design aparecem desabilitados. Confirmado pelo dono em 2026-12-14.
- Fase 7 continua fora: no ambiente local, o acesso usa `dev-auth` e o e-mail é simulado.
- Comunicados e eventos: Admin e Secretaria gerenciam; todos consultam os publicados.
- O membro edita o próprio nome, telefone e data de nascimento. O e-mail é a identidade de login e fica com a Secretaria. **A confirmar.**
- Inscrição em evento não tem controle de vagas.
- Somente o Admin altera perfil, bloqueia acesso, revoga sessões e consulta o histórico.
- Contribuições nos relatórios exigem acesso aos lançamentos (Admin e Tesouraria). **A confirmar.**

## 4. Specs
`openspec/changes/telas-design/specs/`: acesso, perfil-membro, comunicados, eventos, painel, administracao. Decisões em `openspec/changes/telas-design/design.md`.

## 5. Entregue

| Área | Mockup | Conteúdo |
| --- | --- | --- |
| Acesso | A1-3, B1-2, B6 | Entrar, pedir link, ativar convite, sessões; senha desabilitada |
| Perfil e família | A5, B4-5 | Meu perfil, edição, família, data de nascimento |
| Comunicados | A6-7, B13-14 | Lista, detalhe, imagem, publicação e validade |
| Eventos | A8-10, B15-16 | Calendário, lista, detalhe, inscrições |
| Painel do membro | A4, B3 | Cartões, próximos eventos, avisos; sem "Pedidos de Oração" |
| Painel administrativo | B7 | Contadores reais, tarefas pendentes, aniversariantes |
| Aniversariantes | B12 | Lista por mês com idade |
| Usuários e permissões | A20 | Perfil, convite, bloqueio, revogação, proteção do último Admin |
| Relatórios | A23 | Membros ativos, eventos do mês, contribuições, impressão em PDF |
| Auditoria | A24 | Histórico por usuário e período, sem dado pessoal nos detalhes |
| Configurações | A25 | Nome e endereço da igreja, tema claro, escuro e automático |

## 6. Telas e fluxos sem mockup / não definidos

### 6.1 Sem mockup (construídas no padrão visual)
- Novo e editar evento; editar comunicado.
- EBD: classe e matrícula, chamada, folha de chamada, pendências offline.
- Escalas: novo culto, escalar, conflito, ministérios, impressão.
- Células: cadastro, participantes, reunião semanal.
- Financeiro: lançamentos, estorno, comprovante, ofertas da EBD, compromissos, fechamento, balancete.
- LGPD: consentimento, exportação, anonimização.
- Importação: conferência das linhas.
- Cadastro de família.
- Administração: diálogo de ações do usuário, tema escuro.
- Acesso negado, offline, vazio e erro.

### 6.2 Não definidos (sugestões; não implementados)
Nenhum item abaixo tem regra aprovada. O dono precisa decidir antes da implementação.

| Fluxo | Situação atual | Sugestão |
| --- | --- | --- |
| Visitante que vira membro | O vínculo muda pela edição do cadastro, sem registro do ato | Ação "Receber como membro" com data e forma de recepção |
| Transferência, desligamento e falecimento | Existe somente inativação, sem motivo | Motivo e data na inativação; carta de transferência |
| Registro de batismo e entrada | Há a data de batismo; não há data nem forma de entrada | Data e forma de admissão (batismo, profissão de fé, transferência) no histórico do membro |
| Visitante individual na EBD | A aula registra somente a quantidade de visitantes | Cadastro rápido do visitante na chamada, com consentimento, mantendo o total por aula |

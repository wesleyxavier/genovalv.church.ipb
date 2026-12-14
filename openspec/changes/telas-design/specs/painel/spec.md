## ADDED Requirements

### Requirement: Painel do membro
O sistema SHALL mostrar saudação, atalhos, próximos eventos e comunicados recentes.

#### Scenario: Sem conteúdo
- **WHEN** não há evento nem comunicado
- **THEN** o painel mostra estado vazio

### Requirement: Painel administrativo
O sistema SHALL mostrar a Admin e Secretaria contadores reais de membros, eventos e avisos, e tarefas pendentes derivadas dos dados.

#### Scenario: Tarefas derivadas
- **WHEN** há comunicado em rascunho ou convite sem uso
- **THEN** o painel lista a tarefa com link para a tela

#### Scenario: Perfil sem acesso
- **WHEN** um Membro abre o Início
- **THEN** o sistema mostra o painel do membro, sem contadores

### Requirement: Aniversariantes
O sistema SHALL listar para Admin e Secretaria os aniversariantes do mês.

#### Scenario: Sem data ou inativo
- **WHEN** o membro não tem data de nascimento ou está inativo
- **THEN** o membro não aparece

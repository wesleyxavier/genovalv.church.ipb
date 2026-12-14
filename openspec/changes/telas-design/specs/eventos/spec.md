## ADDED Requirements

### Requirement: Gestão de eventos
O sistema SHALL permitir que Admin e Secretaria criem, editem, publiquem e cancelem eventos com título, descrição, início, fim, local e responsável.

#### Scenario: Data inválida
- **WHEN** o fim antecede o início
- **THEN** o sistema recusa

#### Scenario: Cancelamento
- **WHEN** um evento publicado é cancelado
- **THEN** o evento continua visível como Cancelado

### Requirement: Agenda
O sistema SHALL mostrar calendário mensal, lista e detalhe dos eventos publicados, com datas em `America/Sao_Paulo`.

#### Scenario: Rascunho
- **WHEN** um Membro abre a agenda
- **THEN** rascunhos não aparecem

### Requirement: Minhas inscrições
O sistema SHALL permitir inscrição e cancelamento da própria inscrição em evento publicado, sem controle de vagas.

#### Scenario: Inscrição repetida
- **WHEN** o usuário se inscreve duas vezes
- **THEN** existe uma única inscrição

#### Scenario: Evento cancelado ou encerrado
- **WHEN** o usuário tenta se inscrever
- **THEN** o sistema recusa

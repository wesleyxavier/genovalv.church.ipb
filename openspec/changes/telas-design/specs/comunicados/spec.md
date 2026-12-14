## ADDED Requirements

### Requirement: Gestão de comunicados
O sistema SHALL permitir que Admin e Secretaria criem, editem, publiquem e retirem comunicados com título, conteúdo, imagem opcional, data e validade.

#### Scenario: Publicação
- **WHEN** a Secretaria publica um comunicado válido
- **THEN** o comunicado aparece na lista e no painel

#### Scenario: Dados inválidos
- **WHEN** falta título ou conteúdo, ou a validade antecede a publicação
- **THEN** o sistema recusa e indica o campo

#### Scenario: Sem permissão
- **WHEN** um Membro tenta criar um comunicado
- **THEN** o sistema nega

### Requirement: Consulta de comunicados
O sistema SHALL listar com paginação os comunicados publicados e vigentes e abrir o detalhe.

#### Scenario: Rascunho, expirado ou retirado
- **WHEN** um Membro consulta a lista
- **THEN** esses comunicados não aparecem

#### Scenario: Conteúdo com marcação
- **WHEN** o conteúdo tem HTML ou script
- **THEN** a tela não executa o código

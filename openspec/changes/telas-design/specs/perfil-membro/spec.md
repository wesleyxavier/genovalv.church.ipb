## ADDED Requirements

### Requirement: Meu perfil
O sistema SHALL mostrar ao usuário autenticado os próprios dados e a própria família.

#### Scenario: Consulta
- **WHEN** o usuário abre Meu perfil
- **THEN** o sistema mostra Dados Pessoais e Família somente desse usuário

### Requirement: Edição dos próprios dados
O sistema SHALL permitir que o usuário edite nome, telefone e data de nascimento, e SHALL recusar outros campos.

#### Scenario: Edição válida
- **WHEN** o usuário salva um telefone novo
- **THEN** o sistema grava e registra a ação na auditoria

#### Scenario: Campo proibido
- **WHEN** a requisição altera perfil, situação, e-mail ou outro membro
- **THEN** o sistema responde com erro de permissão e não grava

### Requirement: Família
O sistema SHALL permitir que Admin e Secretaria agrupem membros em uma família.

#### Scenario: Vínculo
- **WHEN** a Secretaria adiciona um membro a uma família
- **THEN** a ficha e a lista mostram a família

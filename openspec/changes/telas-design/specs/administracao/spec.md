## ADDED Requirements

### Requirement: Usuários e permissões
O sistema SHALL permitir que somente o Admin consulte usuários, altere perfil, envie convite, bloqueie o acesso e revogue sessões.

#### Scenario: Bloqueio
- **WHEN** o Admin bloqueia um usuário
- **THEN** as sessões são removidas e novo login é negado

#### Scenario: Último administrador
- **WHEN** a ação deixaria o sistema sem Admin ativo
- **THEN** o sistema recusa

### Requirement: Auditoria
O sistema SHALL registrar ações administrativas e SHALL mostrar ao Admin um histórico filtrável por usuário e período, sem PII nos detalhes.

#### Scenario: Registro
- **WHEN** um comunicado é publicado ou uma permissão muda
- **THEN** o histórico mostra autor, ação, data e entidade

### Requirement: Relatórios
O sistema SHALL oferecer membros ativos, eventos do mês e contribuições agregadas, com exportação por impressão em PDF.

#### Scenario: Contribuições
- **WHEN** um usuário sem acesso financeiro abre Relatórios
- **THEN** contribuições não aparecem

### Requirement: Configurações
O sistema SHALL permitir que o Admin edite nome e endereço da igreja, e que cada pessoa escolha tema claro, escuro ou automático.

#### Scenario: Tema
- **WHEN** a pessoa escolhe automático
- **THEN** a tela segue o tema do aparelho

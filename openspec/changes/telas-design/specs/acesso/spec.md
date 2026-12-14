## ADDED Requirements

### Requirement: Tela de entrada sem senha
O sistema SHALL oferecer uma tela de entrada no visual do design, com e-mail para link de acesso e botão Google, com o campo de senha do design desabilitado.

#### Scenario: Pedido de link
- **WHEN** a pessoa informa um e-mail e pede o link
- **THEN** a tela mostra a mesma confirmação para e-mail cadastrado ou não

#### Scenario: Ambiente local
- **WHEN** `APP_ENV=dev`
- **THEN** a tela oferece a entrada por perfil de `dev-auth`

### Requirement: Primeiro acesso por convite
O sistema SHALL ativar o acesso por um convite de uso único com validade de 24h.

#### Scenario: Convite válido
- **WHEN** a pessoa abre o convite e confirma
- **THEN** o convite fica usado e a sessão começa

#### Scenario: Convite expirado ou usado
- **WHEN** a pessoa abre um convite expirado ou usado
- **THEN** o sistema recusa e orienta a pedir outro

### Requirement: Campos de senha desabilitados
O sistema SHALL mostrar os campos de senha do design (login, ativação e alterar senha) desabilitados, com aviso de que o acesso é por link ou Google, e MUST NOT enviar, receber nem armazenar senha.

#### Scenario: Campo visível
- **WHEN** a pessoa abre login, ativação ou alterar senha
- **THEN** os campos de senha aparecem desabilitados com o aviso

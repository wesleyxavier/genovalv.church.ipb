# Delta Spec: celulas

## ADDED Requirements

### Requirement: Gestão de células
The system SHALL permitir que somente Admin e Secretaria criem e editem células e seus participantes.

#### Scenario: Criar célula
- **WHEN** os dados têm líder ativo, anfitrião, dia 0 a 6 e horário HH:MM
- **THEN** a célula é criada e listada

#### Scenario: Dados inválidos
- **WHEN** dia, horário, nome ou líder são inválidos
- **THEN** a resposta é 422

#### Scenario: Participante repetido
- **WHEN** o membro já participa
- **THEN** não há duplicação

#### Scenario: Líder tenta editar
- **WHEN** um LiderCelula tenta criar ou editar célula
- **THEN** a resposta é 403

### Requirement: Reunião semanal
The system SHALL registrar presentes, visitantes, oferta e pedidos de oração, uma reunião por célula e data.

#### Scenario: Registro pelo líder
- **WHEN** o líder da célula, Admin ou Secretaria registra a reunião
- **THEN** ela aparece no histórico e nenhum lançamento financeiro é criado

#### Scenario: Célula alheia
- **WHEN** um líder registra reunião de outra célula
- **THEN** a resposta é 404

#### Scenario: Data repetida
- **WHEN** já existe reunião na data
- **THEN** a resposta é 409 `ERR_REUNIAO_DUPLICADA` e a UI oferece editar

#### Scenario: Valores inválidos
- **WHEN** há número negativo, data futura, célula inativa ou pedido de oração acima de 1000 caracteres
- **THEN** a resposta é 422

### Requirement: Visibilidade das células
The system SHALL mostrar células e pedidos de oração somente a Admin, Secretaria e ao líder da célula.

#### Scenario: Líder
- **WHEN** o LiderCelula lista células
- **THEN** vê somente as que lidera

#### Scenario: Perfil sem acesso
- **WHEN** outro perfil acessa células
- **THEN** a resposta é 403

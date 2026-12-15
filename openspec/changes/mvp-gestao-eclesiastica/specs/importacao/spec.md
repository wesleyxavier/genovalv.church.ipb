# Delta Spec: importacao

## ADDED Requirements

### Requirement: Parse no navegador com preview
The system SHALL ler CSV e XLSX em Web Worker e mostrar linhas válidas e rejeitadas antes do envio.

#### Scenario: Arquivo válido
- **WHEN** o usuário seleciona um arquivo no modelo
- **THEN** vê contagem e motivos por linha, e nada é enviado antes da confirmação

#### Scenario: Arquivo inválido
- **WHEN** o formato, o cabeçalho, o tamanho ou o limite de linhas é inválido, ou o arquivo está vazio
- **THEN** a UI mostra erro acessível sem travar

#### Scenario: Sem consentimento
- **WHEN** uma linha de membro não tem data de consentimento
- **THEN** a linha é rejeitada no preview

#### Scenario: Modelo para download
- **WHEN** o usuário pede o modelo
- **THEN** recebe CSV com cabeçalho e dados fictícios

### Requirement: Lotes atômicos e idempotentes
The system SHALL receber lotes de até 50 registros com `import_id`, revalidando tudo no backend e gravando tudo ou nada.

#### Scenario: Lote válido
- **WHEN** todos os registros são válidos
- **THEN** são gravados e a resposta informa inseridos e ignorados

#### Scenario: Um registro inválido
- **WHEN** qualquer registro viola regra de domínio
- **THEN** nada do lote é gravado e a resposta indica a linha e o código

#### Scenario: Reenvio do lote
- **WHEN** o mesmo `import_id` e sequência são reenviados com o mesmo conteúdo
- **THEN** o resultado original é devolvido sem duplicar

#### Scenario: Reenvio com conteúdo diferente
- **WHEN** o mesmo `import_id` e sequência chegam com outro conteúdo
- **THEN** a resposta é 422 sem gravação

#### Scenario: Lote excedido ou vazio
- **WHEN** há mais de 50 registros ou nenhum
- **THEN** a resposta é 422

#### Scenario: CPF repetido
- **WHEN** o CPF já existe no banco
- **THEN** o registro é ignorado e contado; CPF repetido dentro do lote rejeita o lote

#### Scenario: Falha no meio da importação
- **WHEN** um lote falha depois de outros aceitos
- **THEN** a UI mostra os lotes concluídos e permite retomar sem duplicar

### Requirement: Permissão por tipo
The system SHALL permitir a Admin importar membros e saldos, à Secretaria somente membros e à Tesouraria somente saldos.

#### Scenario: Tipo permitido
- **WHEN** a Tesouraria importa saldo válido em competência aberta
- **THEN** há lançamento com categoria `SALDO_INICIAL` no fundo indicado

#### Scenario: Tipo não permitido
- **WHEN** um perfil envia um tipo fora da sua permissão
- **THEN** a resposta é 403 sem gravação

#### Scenario: Saldo duplicado ou mês fechado
- **WHEN** já há saldo inicial no fundo e competência, ou o mês está fechado
- **THEN** a resposta é 409 e nada é gravado

#### Scenario: Perfil importado
- **WHEN** um arquivo de membros traz coluna de perfil
- **THEN** a coluna é ignorada e o perfil é `Membro`

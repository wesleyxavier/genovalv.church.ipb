# Delta Spec: financeiro

## ADDED Requirements

### Requirement: Lançamentos imutáveis por fundo
The system SHALL permitir que somente Admin e Tesouraria lancem entradas e saídas, em centavos, vinculadas a um fundo, sem UPDATE ou DELETE.

#### Scenario: Lançamento válido
- **WHEN** um perfil permitido envia tipo, fundo, categoria, descrição, valor positivo e competência aberta
- **THEN** o lançamento é criado com autor e instante

#### Scenario: Dados inválidos
- **WHEN** o valor não é inteiro positivo, o fundo não existe, o tipo é inválido ou a competência é futura
- **THEN** a resposta é 422 sem gravação

#### Scenario: Alteração direta
- **WHEN** há UPDATE ou DELETE no banco
- **THEN** a operação é abortada com `ERR_LANCAMENTO_IMUTAVEL`

#### Scenario: Secretaria ou outro perfil
- **WHEN** um perfil sem permissão tenta lançar
- **THEN** a resposta é 403

#### Scenario: Offline
- **WHEN** não há rede
- **THEN** as ações financeiras ficam bloqueadas com aviso e nada entra na Outbox

### Requirement: Estorno
The system SHALL corrigir lançamentos somente por estorno integral com justificativa e referência ao original.

#### Scenario: Estorno válido
- **WHEN** um perfil permitido estorna um lançamento
- **THEN** é criado um `ESTORNO` com o mesmo valor em competência aberta

#### Scenario: Original em mês fechado
- **WHEN** o original pertence a competência fechada
- **THEN** o estorno é gravado na competência aberta, sem alterar o fechamento

#### Scenario: Estorno duplicado, de estorno ou sem justificativa
- **WHEN** o lançamento já foi estornado, é um estorno ou falta justificativa
- **THEN** a resposta é 409 ou 422 sem gravação

### Requirement: Fechamento mensal
The system SHALL fechar uma competência uma única vez e rejeitar qualquer lançamento posterior nela.

#### Scenario: Fechar
- **WHEN** Admin ou Tesouraria fecha mês atual ou passado
- **THEN** totais, repasse e complemento são gravados com autor e instante

#### Scenario: Lançamento em mês fechado
- **WHEN** há entrada, saída ou estorno na competência fechada
- **THEN** a resposta é 409 `ERR_COMPETENCIA_FECHADA`

#### Scenario: Fechamento repetido ou futuro
- **WHEN** a competência já está fechada ou é futura
- **THEN** a resposta é 409 ou 422

#### Scenario: Virada de mês em São Paulo
- **WHEN** um lançamento sem competência é criado em `2027-01-01T01:00:00Z`
- **THEN** a competência é `2026-12`

### Requirement: Cálculo de repasse missionário
The system SHALL calcular compromissos ativos, arrecadação líquida do fundo `MISSOES`, complemento do caixa geral e saldo.

#### Scenario: Arrecadação insuficiente
- **WHEN** compromissos somam 300000 e a arrecadação líquida é 250000
- **THEN** o complemento é 50000 e o saldo é 0

#### Scenario: Arrecadação excedente
- **WHEN** compromissos somam 300000 e a arrecadação líquida é 350000
- **THEN** o complemento é 0 e o saldo é 50000

#### Scenario: Estorno de entrada missionária
- **WHEN** uma entrada de `MISSOES` é estornada na competência
- **THEN** a arrecadação líquida diminui

#### Scenario: Sem compromissos
- **WHEN** não há compromisso ativo
- **THEN** o total e o complemento são 0

#### Scenario: Manter compromissos
- **WHEN** Admin ou Tesouraria cria, edita ou desativa compromisso
- **THEN** o cálculo de meses abertos muda e o de meses fechados permanece

### Requirement: Confirmação de oferta EBD
The system SHALL efetivar uma oferta pendente em um único lançamento no fundo `GERAL` e marcá-la `CONFIRMADA` na mesma transação.

#### Scenario: Confirmação
- **WHEN** Admin ou Tesouraria confirma o envelope
- **THEN** há um lançamento `ENTRADA` e a pendência fica `CONFIRMADA` com autor e instante

#### Scenario: Confirmação repetida ou concorrente
- **WHEN** a pendência já foi confirmada
- **THEN** a resposta é 409 `ERR_OFERTA_JA_CONFIRMADA` e não há segundo lançamento

#### Scenario: Mês fechado
- **WHEN** a competência atual está fechada
- **THEN** a resposta é 409 e a oferta continua `PENDENTE`

### Requirement: Comprovantes por URL assinada
The system SHALL enviar e baixar comprovantes por URL HMAC válida por 5 minutos, anexada somente na criação do lançamento.

#### Scenario: Upload e anexo
- **WHEN** o usuário obtém a URL, envia PDF, JPEG ou PNG de até 5 MB e cria o lançamento
- **THEN** chave e SHA-256 ficam no lançamento e o download autorizado funciona

#### Scenario: URL expirada ou adulterada
- **WHEN** a assinatura, a chave ou o prazo não conferem
- **THEN** a resposta é 403

#### Scenario: Arquivo inválido ou ausente
- **WHEN** o tipo ou tamanho é inválido, o hash não confere ou a chave não existe
- **THEN** a resposta é 422 sem lançamento

#### Scenario: Órfão
- **WHEN** a rotina diária encontra arquivo sem lançamento há mais de 24 horas
- **THEN** o arquivo é removido

### Requirement: Resumo e balancete
The system SHALL apresentar o consolidado por competência e fundo a Admin, Tesouraria e Secretaria, imprimível como PDF.

#### Scenario: Balancete
- **WHEN** um perfil permitido consulta a competência
- **THEN** vê entradas, saídas, estornos, saldo por fundo, missões e estado do fechamento, formatados em R$

#### Scenario: Competência sem movimento
- **WHEN** não há lançamentos
- **THEN** os totais são zero

#### Scenario: Acesso restrito
- **WHEN** a Secretaria pede lançamentos individuais ou outro perfil pede o balancete
- **THEN** a resposta é 403

# Delta Spec: escalas

## ADDED Requirements

### Requirement: Cultos
The system SHALL permitir que Admin e Secretaria criem e editem cultos com título, data, início e fim.

#### Scenario: Culto válido
- **WHEN** os dados são válidos
- **THEN** o culto aparece na lista por data

#### Scenario: Horário inválido
- **WHEN** o fim não é posterior ao início ou o formato é inválido
- **THEN** a resposta é 422

#### Scenario: Excluir culto com escala
- **WHEN** há itens escalados
- **THEN** a resposta é 409 `ERR_CULTO_COM_ESCALA`

#### Scenario: Mudança de horário cria sobreposição
- **WHEN** a edição faz um escalado ficar em dois cultos simultâneos
- **THEN** a resposta é 409 `ERR_CONFLITO_ESCALA` sem alteração

### Requirement: Gestão de escala por ministério
The system SHALL permitir criar, editar, confirmar e remover itens a Admin e Secretaria, e a LiderMinisterio somente no próprio ministério.

#### Scenario: Escalar
- **WHEN** um gestor permitido escala membro ativo com ministério e função
- **THEN** o item é criado como não confirmado

#### Scenario: Ministério alheio
- **WHEN** o líder tenta gerenciar outro ministério
- **THEN** a resposta é 403 ou 404 sem gravação

#### Scenario: Membro inativo
- **WHEN** o membro está inativo ou anonimizado
- **THEN** a resposta é 422

### Requirement: Bloqueio de conflito
The system SHALL impedir o mesmo membro em duas funções no mesmo culto ou em cultos sobrepostos.

#### Scenario: Mesmo culto
- **WHEN** o membro já está no culto
- **THEN** a resposta é 409 `ERR_CONFLITO_ESCALA` com o culto e o ministério conflitantes

#### Scenario: Cultos sobrepostos
- **WHEN** os intervalos na mesma data se sobrepõem
- **THEN** a resposta é 409 `ERR_CONFLITO_ESCALA`

#### Scenario: Cultos adjacentes
- **WHEN** um culto termina exatamente quando o outro começa
- **THEN** a escala é aceita

#### Scenario: Concorrência
- **WHEN** duas escalações conflitantes chegam ao mesmo tempo
- **THEN** somente uma é gravada

### Requirement: Substituição
The system SHALL trocar o membro escalado aplicando as mesmas regras de conflito.

#### Scenario: Substituição válida
- **WHEN** o gestor indica substituto sem conflito
- **THEN** o item passa ao substituto como não confirmado

#### Scenario: Substituto em conflito
- **WHEN** o substituto tem conflito
- **THEN** a resposta é 409 e o item original permanece

### Requirement: Consulta online, offline e impressão
The system SHALL permitir a qualquer perfil consultar escalas, inclusive offline por cache cifrado, e imprimi-las.

#### Scenario: Consulta online
- **WHEN** um usuário autenticado abre as escalas
- **THEN** vê cultos, ministérios, funções e nomes de exibição, sem CPF ou telefone

#### Scenario: Consulta offline
- **WHEN** não há rede e existe cache
- **THEN** a escala é mostrada com a data da última sincronização e as mutações ficam desabilitadas

#### Scenario: Offline sem cache
- **WHEN** não há rede nem cache
- **THEN** a UI informa que é preciso conectar

#### Scenario: Impressão
- **WHEN** o usuário imprime a escala
- **THEN** sai uma tabela sem menu nem controles

### Requirement: Vínculos de ministério
The system SHALL permitir que Admin e Secretaria definam líderes e membros de cada ministério.

#### Scenario: Definir líder
- **WHEN** um líder é vinculado a um ministério
- **THEN** ele passa a gerir as escalas e a ver a equipe desse ministério

#### Scenario: Vínculo repetido ou perfil sem permissão
- **WHEN** o vínculo já existe ou outro perfil tenta alterá-lo
- **THEN** não há duplicação e o perfil sem permissão recebe 403

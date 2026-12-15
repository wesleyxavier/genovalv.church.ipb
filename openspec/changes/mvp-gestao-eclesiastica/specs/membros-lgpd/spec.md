# Delta Spec: membros-lgpd

## ADDED Requirements

### Requirement: Cadastro de membros com consentimento
The system SHALL criar e editar membros somente por Admin ou Secretaria, exigindo versão e data de consentimento LGPD.

#### Scenario: Cadastro válido
- **WHEN** Admin ou Secretaria envia dados válidos com consentimento
- **THEN** o membro é criado com UUID v7 e `consentimento_lgpd_em` em UTC

#### Scenario: Sem consentimento
- **WHEN** o consentimento não é marcado
- **THEN** a resposta é 422 `ERR_CONSENTIMENTO_OBRIGATORIO` e nada é gravado

#### Scenario: Campos inválidos
- **WHEN** nome, e-mail, telefone, data de batismo ou dígitos do CPF são inválidos
- **THEN** a resposta é 422 com o código de cada campo

#### Scenario: CPF duplicado
- **WHEN** o CPF já pertence a outro membro da igreja
- **THEN** a resposta é 409 `ERR_CPF_DUPLICADO`

#### Scenario: Escalonamento de perfil
- **WHEN** a Secretaria tenta atribuir perfil diferente de `Membro` ou editar um Admin
- **THEN** a resposta é 403 sem alteração

### Requirement: Busca com escopo e máscara
The system SHALL listar membros paginados, filtrados pelo escopo do perfil, sem CPF ou telefone completos.

#### Scenario: Busca global
- **WHEN** Admin ou Secretaria busca por nome ou e-mail com filtro de situação
- **THEN** recebe a página com total, CPF mascarado e nenhum registro de auditoria

#### Scenario: Escopo restrito
- **WHEN** ProfessorEBD, LiderCelula ou LiderMinisterio lista membros
- **THEN** recebe somente dados básicos da própria turma, célula ou equipe

#### Scenario: Caracteres especiais
- **WHEN** a busca contém `%`, `_` ou aspas
- **THEN** são tratados como texto literal

### Requirement: Auditoria de leitura sensível
The system SHALL gravar `auditoria_acesso_dados` em toda resposta que contenha CPF ou telefone completos.

#### Scenario: Ficha detalhada
- **WHEN** Admin, Secretaria ou o titular abre a ficha com CPF ou telefone
- **THEN** um registro grava ator, alvo, campos, `trace_id` e instante

#### Scenario: Falha na auditoria
- **WHEN** a gravação da auditoria falha
- **THEN** nenhum dado sensível é retornado

#### Scenario: Perfil sem permissão
- **WHEN** outro perfil abre a ficha de um membro do seu escopo
- **THEN** recebe somente dados básicos, sem CPF, telefone ou auditoria

### Requirement: Inativação e retenção
The system SHALL calcular `retencao_ate` na inativação: 730 dias para membro ou congregado e 180 dias para visitante.

#### Scenario: Inativação e reativação
- **WHEN** o membro é inativado e depois reativado antes da anonimização
- **THEN** a retenção é preenchida e depois limpa

#### Scenario: Proteções
- **WHEN** alguém tenta inativar a si mesmo ou o último Admin
- **THEN** a resposta é 422 `ERR_OPERACAO_PROTEGIDA`

#### Scenario: Retenção vencida
- **WHEN** a rotina diária encontra ex-membro com `retencao_ate` no passado
- **THEN** o registro é anonimizado, e uma nova execução não altera nada

### Requirement: Anonimização
The system SHALL sobrescrever os dados pessoais preservando o `id` e o histórico.

#### Scenario: Anonimização manual
- **WHEN** Admin ou Secretaria confirma a anonimização
- **THEN** nome vira "Membro Anonimizado", CPF, telefone e e-mail ficam nulos, sessões, convites e vínculos são removidos, e presenças e lançamentos permanecem

#### Scenario: Membro já anonimizado
- **WHEN** há tentativa de editar, reativar ou anonimizar novamente
- **THEN** a resposta é 409 `ERR_MEMBRO_ANONIMIZADO`

### Requirement: Exportação do titular
The system SHALL consolidar cadastro, presenças e contribuições em exportação imprimível como PDF.

#### Scenario: Exportação própria ou por Secretaria
- **WHEN** o titular, Admin ou Secretaria pede a exportação
- **THEN** recebe os dados consolidados, o acesso é auditado e a tela é imprimível

#### Scenario: Exportação de terceiro
- **WHEN** outro perfil pede a exportação de outra pessoa
- **THEN** a resposta é 403 ou 404 sem dados

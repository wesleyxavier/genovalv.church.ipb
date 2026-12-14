# Delta Spec: ebd

## ADDED Requirements

### Requirement: Classes e matrículas
The system SHALL permitir que somente Admin e Secretaria criem, editem classes e gerenciem matrículas.

#### Scenario: Criar classe e matricular
- **WHEN** Admin ou Secretaria cria classe com professor ativo e matricula membros
- **THEN** a classe aparece com professor, faixa etária e total de alunos

#### Scenario: Matrícula repetida
- **WHEN** o membro já está matriculado
- **THEN** a operação não duplica e responde sucesso

#### Scenario: Referência inválida
- **WHEN** professor ou aluno não existe, está inativo ou é de outra igreja
- **THEN** a resposta é 422 sem gravação

#### Scenario: Professor tenta editar
- **WHEN** um ProfessorEBD tenta criar classe ou matricular
- **THEN** a resposta é 403

### Requirement: Chamada dominical
The system SHALL registrar uma chamada por classe e data, com presenças, visitantes, bíblias, revistas e oferta em centavos.

#### Scenario: Registro
- **WHEN** o professor da turma, Admin ou Secretaria salva a chamada
- **THEN** presenças e totais são gravados em uma transação e a confirmação é anunciada

#### Scenario: Turma alheia
- **WHEN** um professor registra chamada de outra turma
- **THEN** a resposta é 404 sem gravação

#### Scenario: Valores inválidos
- **WHEN** há quantidade ou oferta negativa, data futura ou aluno não matriculado
- **THEN** a resposta é 422 sem gravação parcial

### Requirement: Conflitos por Last-Write-Wins
The system SHALL resolver atualizações concorrentes por campo e por presença usando `updated_at` UTC.

#### Scenario: Atualização mais nova
- **WHEN** dois aparelhos alteram campos diferentes
- **THEN** ambas as alterações permanecem

#### Scenario: Atualização antiga chega depois
- **WHEN** chega um valor com `updated_at` anterior ou igual ao gravado
- **THEN** o valor gravado é mantido

#### Scenario: Relógio adiantado
- **WHEN** o `updated_at` do cliente está no futuro
- **THEN** o servidor o limita ao instante atual

### Requirement: Chamada offline
The system SHALL permitir registrar a chamada sem rede, com dados cifrados em AES-GCM-256 e fila Outbox idempotente.

#### Scenario: Registro offline
- **WHEN** o professor salva a chamada sem rede
- **THEN** o item recebe `Idempotency-Key` antes de entrar na fila, é cifrado e a UI mostra pendência

#### Scenario: Sincronização
- **WHEN** a rede volta
- **THEN** a fila é enviada automaticamente, os itens aceitos são removidos e não há duplicação

#### Scenario: Envio interrompido
- **WHEN** a resposta se perde e o item é reenviado
- **THEN** a mesma chave evita efeito duplicado

#### Scenario: Item rejeitado
- **WHEN** o servidor responde erro 4xx diferente de 401
- **THEN** o item fica marcado como falho e visível para correção ou descarte confirmado

#### Scenario: IndexedDB inspecionado
- **WHEN** o armazenamento local é lido diretamente
- **THEN** não há nomes nem presenças em texto claro

#### Scenario: Sem cache prévio
- **WHEN** o professor abre uma turma offline sem pacote local
- **THEN** a UI informa que é preciso conectar

### Requirement: Folha de chamada imprimível
The system SHALL imprimir a folha de chamada em A4 sem menu nem controles.

#### Scenario: Impressão
- **WHEN** o usuário imprime a folha de uma turma permitida
- **THEN** a página lista data, classe, professor, alunos e campos de totais

#### Scenario: Turma sem matrícula
- **WHEN** a turma não tem alunos
- **THEN** a folha mostra o estado vazio e linhas para visitantes

### Requirement: Oferta pendente da classe
The system SHALL criar uma única oferta pendente por chamada com oferta maior que zero, sem lançamento financeiro.

#### Scenario: Oferta informada
- **WHEN** a chamada é salva com oferta positiva
- **THEN** existe uma pendência `PENDENTE` com o valor

#### Scenario: Oferta alterada ou zerada
- **WHEN** a oferta pendente muda ou vai a zero
- **THEN** a pendência é atualizada ou removida

#### Scenario: Oferta já confirmada
- **WHEN** chega novo valor de oferta após a confirmação
- **THEN** a oferta não muda, os demais campos são aplicados e a resposta traz `WARN_OFERTA_JA_CONFIRMADA`

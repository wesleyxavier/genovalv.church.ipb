# PRD — Genova Church

> **Status: SUBSTITUÍDO** por [docs/11.0.0/prd/genova-church.md](../../11.0.0/prd/genova-church.md) em 2026-12-14. Mantido como histórico de descoberta.
>
> **Tipo:** PRD inicial · **Versão:** 1.0.0 · **Data:** 2026-12-13 · **Status:** Em descoberta (não implementar)
> **Fluxo alvo:** OpenSpec
> **Fontes:** [proposta original](genova-church-proposta-original.md) · [mockup](../../11.0.0/design/mockup-telas.webp)

A proposta original vale onde este documento não a altera. Em conflito, este documento prevalece.

## 1. Anotações do dono (2026-12-13)

- Definir duas visões: gestão interna e membros.
- A prioridade é a gestão interna.
- O membro não tem acesso por enquanto. O acesso do membro será avaliado depois.
- Membros podem ganhar no futuro um site responsivo com PWA. App nativo não é necessário.
- Algumas partes podem ser PWA e outras não.
- Primeiro pensar no cadastro: como funciona.
- Pensar também na EBD: professores, salas e cadastros.
- O uso precisa ser simples e fácil para a equipe.
- Futuro: cadastro por conversa. A pessoa fala os dados e a IA preenche o cadastro.
- A EBD é diferente no ponto de acesso. **Significado a confirmar.**

## 2. Decisões fechadas

| Tema | Decisão |
| --- | --- |
| Projeto | Novo e independente da suíte `GenovaChurchs`; sem o UI kit `genova-church-ui` |
| Arquitetura | Monólito modular em Next.js (proposta §13) |
| Mockup | Referência visual. O escopo deste PRD prevalece |
| Situação eclesiástica | Membro, Congregado, Visitante |
| Docker | `Dockerfile` e `docker-compose.yml`, porta 3007 |
| Framework citado como "Nest.js" no relato | Lido como Next.js. **A confirmar** |

## 3. Recorte (provisório)

- **Essencial:** cadastro de membros, importação CSV, cadastros da EBD (salas, professores), acesso da equipe interna.
- **Adiado:** acesso e portal do membro, PWA, cadastro por conversa.
- **Fora do escopo:** igual à proposta §3.1, exceto os cadastros da EBD.

## 4. Pendências

1. Quais papéis da equipe acessam o sistema no MVP?
2. Quais cadastros e rotinas da EBD entram (salas, professores, alunos, matrícula, chamada, escala)?
3. Reaproveitar regras do PRD EBD existente (`../GenovaChurchs/docs/prd/genova-church-sundayschool.md`)?
4. Comunicados e agenda continuam no MVP, sem portal do membro?
5. Quais campos existem na planilha atual de membros?
6. Qual o efeito da desativação de um membro, se o membro não tem conta?
7. Hospedagem, backup e retenção de dados (proposta §18).

As specs atômicas serão escritas depois que as pendências 1 a 4 fecharem.

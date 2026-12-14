# Tasks: [Change Name]

> Regras inegociáveis:
> 1) Trabalhar, testar e commitar EXCLUSIVAMENTE dentro de `worktrees/<branch>/` (nunca na raiz principal).
> 2) Sessão principal: exigir autorização explícita antes de `git commit`, `git push` e `PR`.
> 3) Subagent (em `worktrees/<branch>/`): pode fazer `git commit` local por grupo; PROIBIDO `git push` ou `PR` sem perguntar ao usuário se pode gerar o PR.

## 0. Branch
- [ ] 0.1 Validar base `develop` limpa e criar worktree isolado via `openspec-worktree`:
  `git worktree add worktrees/<branch> -b feature/<nome> develop`
- [ ] 0.1b MOVER (não copiar) a change e todo artefato untracked gerado no propose para dentro do worktree, deixando a branch original LIMPA: `git mv` não se aplica (untracked), use `mv openspec/changes/<change> worktrees/<branch>/openspec/changes/` (PowerShell: `Move-Item`). Validar: `git status --short` na raiz sem a change e sem outros artefatos do propose; no worktree a change aparece como untracked para o primeiro commit. Arquivos untracked que NÃO pertencem a esta change ficam onde estão.
- [ ] 0.2 Validar hook `pre-commit` ativo (`.git/hooks/pre-commit` ou `git config core.hooksPath`) e ligar `graphify-out/cache` do worktree para a pasta mãe via junction/symlink (Windows sem admin: `New-Item -ItemType Junction -Path worktrees/<branch>/graphify-out/cache -Target <repo-root>/graphify-out/cache`; se `graphify-out/graph.json` for gitignored, linkar/inicializar `graphify-out` no worktree).

## 1. [Nome do Grupo 1]
- [ ] 1.1 [Tarefa atômica]
- [ ] 1.2 [Tarefa atômica]

### 1.3 Commit Grupo 1
- [ ] 1.3.1 Sessão principal: pedir autorização -> `git commit` + `git push` | Subagent: `git commit` local em `worktrees/<branch>/` (sem push)

## 2. [Nome do Grupo 2]
- [ ] 2.1 [Tarefa atômica]

### 2.2 Commit Grupo 2
- [ ] 2.2.1 Sessão principal: pedir autorização -> `git commit` + `git push` | Subagent: `git commit` local em `worktrees/<branch>/` (sem push)

## 3. Execute Tests (Unit / Integration / E2E)
- [ ] 3.1 Executar suíte de testes unitários/integração dentro de `worktrees/<branch>/` (via Docker apenas se especificado no PRD/change ou exigido por Java/Kotlin/Mobile) e confirmar 100% pass
- [ ] 3.2 Se a change tocar Frontend/UI: executar testes **E2E** (ferramenta do repo, ex.: Playwright/Cypress) cobrindo os fluxos de `specs/` (via Docker apenas se especificado)

## 4. Pre-PR Checklist
- [ ] 4.1 Atualizar `README.md` com novas features/configurações
- [ ] 4.2 Executar `graphify update .` dentro de `worktrees/<branch>/` antes do commit final/PR
- [ ] 4.3 Se houver PRD vinculado (`docs/<versão>/prd/<slug>.md`) e todas as specs concluídas, atualizar `Status: Implementada`

## 5. Create PR
- [ ] 5.1 Perguntar explicitamente ao usuário se pode fazer `git push` + gerar o PR (`source: feature/<nome>` -> `target: develop`)
- [ ] 5.2 Após confirmação explícita: Commit final (se pendente) + `git push` + criar PR via MCP

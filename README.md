# ARA 262 · Cinema em Grupo

![demo](assets/demo.gif)

![logo](assets/logo.svg)

**O filme acaba, a conversa começa.**

Organiza cineclubes e sessões comentadas: votação de filmes com ranking, sessões com capacidade/inscritos e alerta de superlotação, debates pós-sessão com quórum mínimo — tudo local, sem plataforma externa.

> Local e privado: roda só em `127.0.0.1:2620`, sem rede externa, sem CDN, sem telemetria e sem dependências além da biblioteca padrão. Comunicação externa só aconteceria com endereço/credencial que o próprio usuário indicar; por padrão tudo é simulação/organização local determinística offline, e segredos que aparecerem na entrada são mascarados na saída.

## O que faz

- Núcleo de organização/cálculo do domínio, testável e determinístico (data de referência fixa na demo: 2026-12-16).
- CLI com `demo`, comando principal sobre JSON, `grafico`, `serve` e `--version`.
- API JSON local e página web com identidade visual própria.
- Gráfico SVG gerado pelo próprio código (byte a byte determinístico; `make check` confere com `diff`).

## Demo (saída real conferida)

```console
$ ./bin/ara262 demo
🎬 Cineclube da Praça — votação e sessões comentadas
Filmes na votação: 4 · votos: 84 · vencedor: Maré Baixa
  1. Maré Baixa — 31 votos
  2. O Trem das Seis — 24 votos
  3. A Oficina — 17 votos
  4. Noite Sem Lua — 12 votos
Sessões: 3 (2 comentadas) · inscritos 134/160 (83% de lotação)
Debates com quórum: 2/3
  ⚠ sessão de A Oficina superlotada: 44/40
  ⚠ sessão de A Oficina ainda sem comentário/debate marcado
  ⚠ debate 'Trabalho e humor' sem quórum (6 interessados, mínimo 8)
  token de contato (mascarado): se***2
```

## Print

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

```bash
# Rust (cargo), zero crates externas
./bin/ara262 demo
./bin/ara262 programar exemplo/cineclube-exemplo.json
./bin/ara262 grafico assets/grafico.svg
./bin/ara262 serve   # http://127.0.0.1:2620
make test
make check
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara262","porta":2620}`
- `GET /api/demo` → dados fictícios + resultado
- `POST /api/programar` → JSON do cineclube → análise

## Testes

`make test` roda a suíte do núcleo, da demo/gráfico determinísticos, do mascaramento de segredo e do servidor (health/demo/POST/página). `make check` repete em espírito a conferência de pasta limpa: testes + gráfico com `diff` + demo + comando principal no exemplo.

## Privacidade

Nenhum dado sai da máquina. Nomes e dados da demo/exemplo são fictícios. Tokens/segredos presentes na entrada nunca são ecoados por inteiro.

## Licença

MIT © 2026 allyxzs. Veja `LICENSE`.

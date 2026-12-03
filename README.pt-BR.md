# arquivix-notas (Rust)

**SDK em Rust (1.75+, async com tokio) para a API do [Arquivix Notas](https://notas.arquivix.com).** Cadastre empresas, calcule impostos, emita notas, acompanhe por webhook e baixe PDF e XML. English: [README.md](README.md).

Situação: a NFS-e está em produção. NF-e, NFC-e e CT-e funcionam por enquanto só em homologação (teste); a produção vem em breve. Regimes: MEI e Simples Nacional.

Contrato: OpenAPI 0.4.0, 129 operações, cópia em [`spec/openapi.json`](spec/openapi.json). Toda operação tem método, e o teste de cobertura confere. A lista completa de recursos e métodos está no [README.md](README.md).

## Instalação

```toml
[dependencies]
arquivix-notas = "0.4"
tokio = { version = "1", features = ["full"] }
```

## Primeiros passos

Comece com uma chave `arquivix_test_...`: as notas emitidas com ela não têm valor fiscal.

```rust
use arquivix_notas::Arquivix;

let arquivix = Arquivix::builder().build()?; // lê ARQUIVIX_API_KEY
let pagina = arquivix.companies().list(Default::default()).await?;
println!("{} empresas", pagina.data.len());
```

## Faturamento do ano e limite do MEI

```rust
let resumo = arquivix.companies().revenue_summary(&empresa_id, Some(2026)).await?;
// resumo.faturado_ano, resumo.limite_vigente, resumo.percentual_usado,
// resumo.faixa, resumo.por_mes (12 meses)
```

Soma as NFS-e autorizadas do ano pela data de competência e compara com o limite do regime. Sem o ano, usa o ano corrente. `faixa` vale `ok`, `atencao` (a partir de 80% do limite), `passou` ou nulo quando não há limite.

## NF-e, NFC-e e CT-e (homologação)

```rust
arquivix.companies().get_nfe_settings(&empresa_id, Some("sefaz")).await?;
let validacao = arquivix.invoices().validate(&corpo_nfe, false).await?; // simulação, nada é emitido
let aceita = arquivix.invoices().create_nfe(&corpo_nfe, Some("pedido-1")).await?;
let pronto = arquivix.cte().readiness(&empresa_id).await?;
```

Uma chave de produção recebe `NFE_PRODUCTION_DISABLED` enquanto a produção não for liberada.

## Sugestão de código de serviço (prévia)

`service_codes().suggest` segue a rota `GET /service-codes/suggest`, que ainda não está no contrato publicado; até entrar, a API pode responder `404`.

```rust
let dados = arquivix.service_codes().suggest("criação de sites", Some(&empresa_id)).await?;
// dados.candidatos[0].c_trib_nac, .descricao, .confianca; dados.aviso_mei para empresa MEI
```

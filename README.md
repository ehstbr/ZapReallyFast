# ZapReallyFast

<p align="center">
  <img src="docs/assets/images/logo.svg" alt="Ícone do ZapReallyFast" width="96" height="96">
</p>

Cliente nativo de WhatsApp para Debian e Ubuntu (amd64), mantido por [Eduardo Henrique Teixeira](https://github.com/ehstbr).

O ZapReallyFast tem desenvolvimento próprio a partir do [ZapFast original](https://github.com/crmne/zapfast). Mantém várias contas na mesma janela e oferece uma caixa de entrada global opcional. É escrito em Rust com egui e conecta-se ao WhatsApp pelo [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust).

## Instalação

Abra a [compilação mais recente concluída com sucesso](https://github.com/ehstbr/ZapReallyFast/actions/workflows/build-deb.yml?query=is%3Asuccess), baixe o artefato em **Artifacts** e extraia o ZIP. Na pasta extraída, verifique e instale o pacote:

```sh
sha256sum -c SHA256SUMS
sudo apt install ./zapreallyfast_*_amd64.deb
```

O pacote substitui a instalação anterior do `zapfast` e usa os mesmos caminhos de dados para aproveitar as contas e configurações já salvas. O comando no terminal continua sendo `zapfast`. Feche a versão antiga antes de instalar.

Para vincular uma conta nova, abra o ZapReallyFast e escaneie o QR Code pelo WhatsApp no celular em **Aparelhos conectados → Conectar um aparelho**.

## Desenvolvimento

O [guia de empacotamento](PACKAGING.md) mostra como compilar e gerar o DEB localmente. O GitHub Actions gera um pacote para cada atualização da `main`.

Este é um cliente não oficial. O código é distribuído sob a [licença MIT](LICENSE), com os créditos e avisos de terceiros em [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

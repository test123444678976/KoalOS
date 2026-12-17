<div align="center">

# 🐨 KoalOS Ultimate Desktop Edition

**Um Sistema Operativo Bare-Metal 64-bit escrito de raiz em Rust e Assembly para Raspberry Pi 4 Model B**

[![Build Status](https://img.shields.io/badge/Build-GitHub_Actions-2088FF?style=for-the-badge&logo=github-actions&logoColor=white)](#)
[![Architecture](https://img.shields.io/badge/Arch-ARM64_%2F_AArch64-E05D44?style=for-the-badge&logo=arm&logoColor=white)](#)
[![Language](https://img.shields.io/badge/Rust-100%25_no__std-000000?style=for-the-badge&logo=rust&logoColor=white)](#)
[![Hardware](https://img.shields.io/badge/Hardware-Raspberry_Pi_4B-C51A4A?style=for-the-badge&logo=raspberry-pi&logoColor=white)](#)

*Zero Linux. Zero dependências de sistema. 100% controlo direto sobre o silício Broadcom BCM2711.*

</div>

---

## ✨ Visão Geral

O **KoalOS** é um sistema operativo completo *bare-metal* desenvolvido para explorar todo o potencial da arquitetura **ARM64 (Cortex-A72)** na **Raspberry Pi 4B**. Arranca diretamente a partir do cartão microSD em milissegundos e apresenta um ambiente gráfico moderno com janelas, barra de tarefas, gestor de desempenho e terminal integrado.

### 🚀 Funcionalidades Principais

* 🖥️ **Motor Gráfico HDMI 32-bit (`1280x720`):** Comunicação direta com a GPU **VideoCore VI** via Mailbox e *Double Buffering* em RAM para gráficos sem cintilação (*flicker-free*).
* 🪟 **KoalOS Desktop Environment:** Interface estilo desktop moderno com Barra de Tarefas centrada, **Menu Iniciar** flutuante, ícones no ambiente de trabalho e cursor gráfico.
* 📊 **Gestor de Tarefas em Tempo Real:** Leitura direta dos sensores internos do SoC BCM2711 (temperatura da CPU em °C), consumo de memória Heap e estado dos núcleos.
* 📂 **Sistema de Ficheiros Virtual (VFS):** Estrutura hierárquica nativa (`C:\Users\Koala`, `Desktop`, `Documents`, `System`) com leitura e criação dinâmica de ficheiros.
* 💻 **KoalOS PowerShell:** Consola interativa com suporte a comandos internos (`help`, `ls`, `mem`, `temp`, `menu`, `ver`, `clear`).
* 🧠 **Gestão Dinâmica de Memória:** Alocador *Heap* dedicado de **64 MB** (`linked_list_allocator`) sobre `#![no_std]`.
* ⚡ **Bootloader Multi-Core AArch64:** Isolamento de núcleos, ativação de unidades vetoriais **FPU / NEON** e limpeza automática da secção `.bss`.

---

## 🏗️ Arquitetura do Sistema

```text
KoalOS/
├── .github/workflows/build.yml   # Compilação automática na cloud (gera kernel8.img)
├── .cargo/config.toml            # Configuração do alvo bare-metal aarch64-unknown-none
├── src/
│   ├── boot.s                    # Arranque Assembly AArch64, FPU/NEON e Stack
│   ├── main.rs                   # Ponto de entrada do Kernel (kmain) e Loop Principal
│   ├── allocator.rs              # Gestor de memória Heap dinâmico (64 MB)
│   ├── mailbox.rs                # Protocolo de comunicação CPU <-> GPU VideoCore VI
│   ├── fb.rs                     # Driver Framebuffer HDMI e renderizador 2D
│   ├── font8x8.inc               # Tipografia bitmap nativa embutida
│   ├── desktop.rs                # Gestor de Janelas, Barra de Tarefas e Apps
│   ├── fs.rs                     # Sistema de Ficheiros Virtual em memória
│   ├── timer.rs                  # System Timer de 64-bit e controlo do LED ACT
│   └── uart.rs                   # Driver Mini UART (115200 baud) para depuração
├── link.ld                       # Linker Script alinhado no endereço físico 0x80000
├── Cargo.toml                    # Dependências e perfil de otimização LTO
└── config.txt                    # Parâmetros de arranque do firmware da Raspberry Pi 4B
```

---

## 🛠️ Como Compilar (Automático via GitHub Actions)

Não precisas de instalar compiladores cruzados no teu computador:

1. Faz **push** de qualquer alteração para a branch `main` ou `master`.
2. Acede ao separador **Actions** deste repositório no GitHub.
3. Abre a execução mais recente de **Build KoalOS Ultimate (Raspberry Pi 4B)**.
4. Na secção **Artifacts**, descarrega o pacote **`KoalOS-Ultimate-RPi4B`** (contém o `kernel8.img` e o `config.txt`).

---

## 💾 Instalação na Raspberry Pi 4B

1. Formata um cartão **microSD** em **FAT32**.
2. Descarrega os ficheiros oficiais de firmware da placa a partir do repositório [raspberrypi/firmware](https://github.com/raspberrypi/firmware/tree/master/boot):
   * `start4.elf`
   * `fixup4.dat`
3. Copia para a **raiz do cartão microSD** os seguintes 4 ficheiros:
   * `start4.elf`
   * `fixup4.dat`
   * `config.txt` *(do Artifact do GitHub)*
   * `kernel8.img` *(do Artifact do GitHub)*
4. Liga um cabo **micro-HDMI** da Raspberry Pi 4B ao teu monitor/TV, insere o cartão microSD e liga a alimentação.

---

## ⌨️ Comandos do KoalOS PowerShell

| Comando | Descrição |
| :--- | :--- |
| `help` | Lista todos os comandos suportados pelo kernel |
| `ls` | Lista os diretórios e ficheiros na pasta atual |
| `mem` | Mostra a utilização atual da memória Heap (KB usados / livres) |
| `temp` | Lê a temperatura real do processador Broadcom BCM2711 |
| `menu` | Abre ou fecha o Menu Iniciar do KoalOS |
| `ver` | Exibe a versão e arquitetura do sistema operativo |
| `clear` | Limpa o histórico do terminal |

---

## 🗺️ Roadmap

- [x] Bootloader AArch64 e ativação FPU/NEON
- [x] Saída HDMI 1280x720 com Double Buffering
- [x] Interface Gráfica Desktop com Janelas e Barra de Tarefas
- [x] Sistema de Ficheiros Virtual em RAM
- [ ] Driver USB xHCI para Rato e Teclado nativos
- [ ] Driver EMMC2 para leitura/escrita física FAT32 no microSD
- [ ] Multitarefa preemptiva (Scheduler) nos 4 núcleos Cortex-A72

---

<div align="center">

Desenvolvido em **Rust** 🦀 para **ARM64** • *KoalOS Project*

</div>

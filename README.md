<div align="center">

<img src="./packaging/linux/kalk.svg" alt="Kalk" width="120" height="120" />

<h1>KALK</h1>

**¿Voy a aprobar? ¿Y qué nota necesito?**<br>
Tu semestre completo en la terminal.

[![English](https://img.shields.io/badge/README-English-blue?style=flat-square)](README_EN.md)
[![Rust](https://img.shields.io/badge/Hecho_con-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Licencia](https://img.shields.io/badge/Licencia-AGPL_v3-blue?style=flat-square)](LICENSE)

![Kalk: girando entre ramos, ingresando la nota que asegura uno y simulando otra](assets/demo_es.gif)

</div>

Le describes a Kalk cómo se evalúa cada ramo y él te dice, en grande, la nota
que necesitas en lo que queda. Sin planillas, sin cuenta y sin tocar el mouse.

- **Te dice por dónde empezar.** Inicio ordena tus ramos del más difícil de
  aprobar al más seguro.
- **Entiende reglas de verdad.** Categorías con peso, descartar las peores
  notas, mínimos, topes, asistencia y exámenes globales.
- **No te miente.** Lo que no tiene nota cuenta como cero: ves tu piso, y al
  lado el techo al que todavía puedes llegar.
- **¿Y si me saco un 70?** Simula notas sin guardar nada.
- **Se llena casi solo.** Pasa el programa del ramo a cualquier IA y revisa cada
  regla antes de importarla.
- **Tus notas son tuyas.** Quedan en tu computador, en JSON plano, con un
  respaldo de un solo archivo.

## Instalación

En **Linux** (x86_64), sin instalar nada más:

```bash
curl -fL https://github.com/yfloress/Kalk/releases/latest/download/kalk-linux-x86_64.tar.gz | tar xz
cd kalk-linux-x86_64
./install.sh --user
```

En un **Mac con chip Apple** es igual, con `kalk-macos-aarch64` en vez de
`kalk-linux-x86_64`.

En otros equipos, o para compilarlo, necesitas [Git](https://git-scm.com/) y
[Rust](https://rustup.rs/) 1.89 o más nuevo:

```bash
git clone https://github.com/yfloress/Kalk.git
cd Kalk
./install.sh --user
```

Después, ejecuta `kalk`. La [guía de instalación](docs/INSTALL_ES.md) cubre cada
sistema, los iconos opcionales y cómo desinstalar.

## Primeros pasos

1. Presiona `n` para crear un ramo: desde una plantilla, desde cero o con IA.
2. Entra con `l`. El cursor cae en la próxima evaluación sin nota.
3. Escribe la nota, por ejemplo `72`, y presiona `Enter`.

| Tecla | Hace |
|-------|------|
| `j` / `k` | Bajar, subir |
| `l` / `h` | Entrar al ramo, volver; desde los ramos, `h` lleva a Inicio |
| `0`-`9` | Escribir la nota de la evaluación elegida |
| `n` / `c` | Nueva evaluación (o ramo), nueva categoría |
| `Enter` / `d` | Editar, eliminar |
| `s` | Simular; otra `s` deja todo como estaba |
| `Ctrl+Z` | Deshacer |
| `/` | Buscar |
| `?` | Todos los atajos |

## Cómo leer la pantalla

| Ves | Significa |
|-----|-----------|
| Número grande | La nota que necesitas; si ya no hay nada que pedir, la que tienes |
| `┃` y `┿` | Dónde se aprueba |
| `◇` | La nota a la que apuntar en una evaluación pendiente |
| `{^,^}` | Asegurado: apruebas aunque saques cero en lo que queda |
| `{o,o}` `{O,o}` `{O,O}` | En camino, exigente, muy difícil o depende del global |
| `{x,x}` | Ya no alcanza |
| `{-,-}` | Todavía no hay notas |

## Preguntas frecuentes

**¿Sirve si mi universidad usa escala de 1 a 7?** Todavía no de forma directa:
Kalk trabaja de 0 a 100, aprueba con 55 por defecto y redondea desde 0,5. La
importación con IA convierte las notas del programa a esa escala.

**¿Puedo compartir un ramo con mis compañeros?** Sí. En la lista de ramos, `e`
guarda su estructura en un archivo, sin tus notas, listo para importar.

**¿Cómo me cambio de computador?** En Inicio, `e` exporta todo a un archivo e
`i` lo importa.

**¿Y si me molestan las animaciones?** Se apagan en Ajustes, con `S`.

## Contribuir

Los errores y las ideas van en
[Issues](https://github.com/yfloress/Kalk/issues). Para programar, `nix develop`
deja el entorno listo y [`AGENTS.md`](AGENTS.md) explica la arquitectura y las
convenciones.

## Licencia

[AGPL-3.0 o posterior](LICENSE).

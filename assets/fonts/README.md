# Fontes

Inter 4.1 (<https://github.com/rsms/inter>), licença SIL Open Font License 1.1
(veja `OFL.txt`). Os arquivos foram reduzidos aos caracteres do português
(latim básico, Latin-1, pontuação, setas) para não pesar no executável:

```
pyftsubset Inter-Regular.ttf --unicodes="U+0020-007E,U+00A0-00FF,U+0131,U+0152-0153,U+02C6,U+02DC,U+2010-2027,U+2030-203A,U+2044,U+20AC,U+2122,U+2190-2195,U+21BA-21BB,U+2212,U+2215,U+2022,U+00B7,U+2713,U+2715,U+2717,U+25B2-25BC" --output-file=Inter-Regular.ttf
```

O mesmo comando gera `Inter-SemiBold.ttf` e `Inter-Bold.ttf`.

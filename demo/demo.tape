# Grabar con: vhs demo/demo.tape
# La TUI necesita al menos 54x28 celdas; 1200x700 con fuente 16 las cumple.

Output demo/demo.gif

Set Shell "sh"
Set FontFamily "monospace"
Set FontSize 16
Set Width 1200
Set Height 700
Set Padding 20
Set Framerate 30
Set TypingSpeed 80ms
Set Theme "Catppuccin Mocha"

# El GIF incluido se grabó con el tape anterior; este bloque evita capturar
# logs de Cargo si se vuelve a grabar desde un checkout sin compilar.
# Compila primero para que el primer frame no sean logs de Cargo.
Type "cargo build"
Enter
Sleep 10s
Type "clear"
Enter
Sleep 1s

# Arranca la aplicación desde la raíz del repo.
Type "cargo run"
Enter
Sleep 2s

# Splash: Enter abre el menú.
Enter
Sleep 1s
# Menú: Enter elige "Start".
Enter
Sleep 2s

# Pregunta 1: bajar y confirmar (j/↓ + Enter).
Down
Sleep 1s
Enter
Sleep 2s

# Pregunta 2: bajar y confirmar de nuevo.
Down
Sleep 1s
Enter
Sleep 2s

# Preguntas 3-12: se responden rápido para llegar al resultado.
Enter
Enter
Enter
Enter
Enter
Enter
Enter
Enter
Enter
Enter
Sleep 3s

# Resultado: s guarda el informe Markdown; q sale.
Type "s"
Sleep 4s
Type "q"
Sleep 1s

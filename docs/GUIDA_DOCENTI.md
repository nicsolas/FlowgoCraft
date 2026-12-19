# Guida per Docenti e Tecnici di Laboratorio

Questa guida spiega come adottare **FlowgoCraft** in un laboratorio scolastico (ITIS, Licei Scientifici, Tecnici Informatici) in meno di 5 minuti, senza stravolgere i materiali didattici esistenti.

---

## 1. Migrazione da Flowgorithm originale in 2 minuti

- **Tutti i tuoi file `.fprg` esistenti funzionano subito**: puoi aprire, modificare, eseguire e risalvare qualsiasi esercizio già preparato con Flowgorithm v3 senza alcuna conversione.
- **Gli studenti a casa su macOS o Linux non restano più indietro**: lo stesso programma gira nativamente su **Windows, macOS (Apple Silicon e Intel) e Linux** con la stessa interfaccia in italiano.
- **Esportazioni pulite**: l'area di lavoro e l'esportazione `.svg` sono completamente prive di filigrane, pronte per relazioni e consegne su Google Classroom o Registro Elettronico.

---

## 2. Installazione in laboratorio (senza privilegi di amministratore)

FlowgoCraft è un **singolo eseguibile nativo** senza dipendenze esterne (non richiede .NET Framework, Java o runtime aggiuntivi).

- **Windows (`x86_64` e `aarch64`)**: estrai `flowgocraft-windows-x86_64.zip` (Intel/AMD) o `flowgocraft-windows-aarch64.zip` (Windows su ARM) e avvia `install.bat` (installa in `%LOCALAPPDATA%\FlowgoCraft` senza richiedere UAC/admin) oppure distribuisci direttamente `flowgocraft.exe` in modalità portable su una cartella di rete.
- **Linux (`x86_64` e `aarch64`)**: estrai `flowgocraft-linux-x86_64.tar.gz` (Intel/AMD) o `flowgocraft-linux-aarch64.tar.gz` (ARM64 / Raspberry Pi) ed esegui `./install.sh` (installa in `~/.local/bin` con icona e associazione `.fprg`).
- **macOS (`aarch64` e `x86_64`)**: estrai l'archivio per Apple Silicon (`aarch64`) o Intel (`x86_64`) ed esegui `./install.sh` (crea `~/Applications/FlowgoCraft.app` senza `sudo`).

---

## 3. Modalità Verifica (`--exam`)

Durante una verifica in laboratorio sui diagrammi di flusso, puoi avviare FlowgoCraft in **Modalità Verifica**:

```bash
# Windows
flowgocraft.exe --exam

# Linux / macOS
flowgocraft --exam
```

Puoi anche passare direttamente una traccia `.fprg` da aprire all'avvio:

```bash
flowgocraft --exam traccia_verifica.fprg
```

### Cosa blocca la Modalità Verifica
1. **Finestra Codifica disabilitata**: gli studenti non possono visualizzare o copiare la traduzione automatica in Python/C++/Java/C#.
2. **Importazione C++ bloccata**: non è possibile importare sorgenti `.cpp` per generare automaticamente il diagramma.
3. **Esempi pronti nascosti**: il menu *Esempi pronti* non è accessibile.
4. **Integrazione AI / Server MCP bloccata**: disabilitata sia dal menu *Aiuto* sia dalla scorciatoia `Ctrl+Shift+M`.
5. **Nessun controllo aggiornamenti di rete**: nessun popup o richiesta internet durante la prova.
6. **Blocco anti-disattivazione**: quando avviata con `--exam`, la spunta in `Strumenti → Modalità Verifica` è **bloccata** e non può essere rimossa dall'interfaccia.
7. **Riconoscimento visivo immediato**: la barra del titolo mostra `[MODALITÀ VERIFICA]` e in alto a destra compare un badge rosso **`MODALITÀ VERIFICA`** visibile passando tra i banchi.

> **Suggerimento per i tecnici di laboratorio**: su Windows puoi creare un secondo collegamento sul Desktop chiamato `Flowgorithm (Verifica)` con destinazione `"%LOCALAPPDATA%\FlowgoCraft\flowgocraft.exe" --exam`.

---

## 4. Verifica e correzione rapida delle consegne da terminale

Una volta raccolti i file `.fprg` consegnati dalla classe in una cartella (es. `consegne/`), puoi controllarli in pochi secondi:

### Controllo sintattico di tutta la classe (`--check`)
Verifica che tutti i file `.fprg` siano validi, leggibili e conta le istruzioni di ciascuno:

```bash
flowgocraft --check consegne/*.fprg
```

Output di esempio:
```text
OK  ( 14 stmt) consegne/rossi_mario.fprg
OK  ( 18 stmt) consegne/bianchi_anna.fprg
ERR consegne/verdi_luca.fprg: ...
Totale: 2 OK, 1 errori
```

### Esecuzione automatica con input predefiniti (`--cli`)
Puoi testare uno o più diagrammi passando gli input di test tramite pipe:

```bash
printf "5\n" | flowgocraft --cli consegne/rossi_mario.fprg
```

Oppure lanciare uno script rapido su tutta la classe (Linux/macOS/Git Bash):

```bash
for f in consegne/*.fprg; do
  echo "=== $f ==="
  printf "4\n10\n25\n3\n18\n" | flowgocraft --cli "$f"
done
```

### Auto-Grader automatico su tutta la classe (`--grade`)
Crea una suite di test `.fctest.json` (anche direttamente dall'interfaccia grafica in `Programma → Test automatici (Auto-Grader)…`, vedi esempi in `examples/`) e valuta l'intera classe in 1 secondo:

```bash
flowgocraft --grade verifica.fctest.json consegne/*.fprg --csv risultati_classe.csv
```

Il file `risultati_classe.csv` si apre subito in Excel o Google Fogli con colonne `File, Superati, Totali, Percentuale, Esito, Dettagli`.

---

## 5. Esempi pronti per il biennio e triennio

Nel menu `File → Esempi pronti` (disponibile fuori dalla Modalità Verifica) sono già inclusi 6 esercizi classici pronti da proiettare alla LIM:

1. **Pari o Dispari** (`Se / Else` e operatore modulo `%`)
2. **Somma dei primi N numeri** (ciclo `Per` + accumulatore)
3. **Massimo di N numeri** (ciclo `Per` + selezione `Se` annidata)
4. **Media voti con Array 1D** (dichiarazione array dinamico, caricamento e somma)
5. **Matrice 2D (Diagonale 3×3)** (dichiarazione `Intero mat[3][3]`, doppi cicli con `Rows(mat)` / `Cols(mat)` e griglia Variabili 2D con evidenziazione della cella modificata)
6. **Stella con Grafica Tartaruga** (pensiero computazionale e geometria)

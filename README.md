# everybody-codes

## Usage

To run the program against puzzle input:
```bash
cargo run <EVENT_NUMBER> <QUEST_NUMBER> <PART_NUMBER> [-i <INPUT_FILE_PATH>]
```

If the `-i` argument is omitted, the program will look for the puzzle input file at the path: `<EVENT_NUMBER>/<QUEST_NUMBER>/everybody_codes_e<EVENT_NUMBER>_q<QUEST_NUMBER>_p<PART_NUMBER>.txt`. If no such file exists, the program will read from stdin instead.

Input files are expected to be plain ASCII files with LF EOL.

Examples from the puzzles are included as unit tests:
```bash
cargo test --workspace --lib -- --include-ignored
```

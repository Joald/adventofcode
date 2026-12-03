bd() { EXAMPLE=0 PART=1 cargo build; }
t() { export TASK_NUM="$1"; }
dbg() { export DEBUG=$((1 - ${DEBUG:-0})); }
p1() { EXAMPLE=0 PART=1 cargo run; }
p2() { EXAMPLE=0 PART=2 cargo run; }
e1() { EXAMPLE=1 PART=1 cargo run; }
e2() { EXAMPLE=1 PART=2 cargo run; }
_es() {
    task="$(printf "%02d" "$TASK_NUM")"
    for file in tasks/${task}/example_${PART}_*.txt; do
        EXAMPLE="${file#tasks/${task}/example_${PART}_}"
        EXAMPLE="${EXAMPLE%.txt}"
        result=
        if [[ $DEBUG -eq 1 ]]; then
            printf "===== $EXAMPLE =====\n"
            cat $file
            result=$(EXAMPLE=$EXAMPLE cargo run)
        else
            result=$(EXAMPLE=$EXAMPLE cargo run 2>| /tmp/last_output)
        fi
        expected=$(cat "tasks/${task}/output_${PART}_${EXAMPLE}.txt")
        if [[ $result -ne $expected ]]; then
            printf "${EXAMPLE}: Expected: %s, got %s\n" $expected $result
        else
            printf "${EXAMPLE}: ok\n"
        fi
    done
}
es1() { PART=1 _es; }
es2() { PART=2 _es; }
_mke() {
    if [[ -z "${TASK_NUM:-}" ]]; then
        echo "TASK_NUM not set"
        return 1
    fi
    if [[ $# -ne 1 ]]; then
        echo "Expected output not provided or too many args"
        return 1
    fi
    OUT="$1"
    task=$(printf "%02d" "$TASK_NUM")
    max=0
    for f in tasks/${task}/example_${PART}_*.txt(N); do
        EXAMPLE="${f#tasks/${task}/example_${PART}_}"
        EXAMPLE="${EXAMPLE%.txt}"
        (( EXAMPLE > max )) && max=$EXAMPLE
    done
    EXAMPLE=$(( max + 1 ))
    OUT_FILE=tasks/${task}/output_${PART}_${EXAMPLE}.txt
    printf "%s" $OUT > $OUT_FILE
    IN_FILE=tasks/$(printf "%02d" "$TASK_NUM")/example_${PART}_${EXAMPLE}.txt
    "${EDITOR:-vi}" $IN_FILE
    printf "Edited %s, " $IN_FILE
    printf "written %s to %s\n" $OUT $OUT_FILE
}

mke1() { PART=1 _mke "$@"; }
mke2() { PART=2 _mke "$@"; }

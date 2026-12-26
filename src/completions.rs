pub fn generate_completions(shell: &str) -> Result<String, String> {
    match shell.trim().to_ascii_lowercase().as_str() {
        "bash" => Ok(generate_bash()),
        "zsh" => Ok(generate_zsh()),
        "fish" => Ok(generate_fish()),
        other => Err(format!(
            "Unsupported shell '{}'. Supported shells: bash, zsh, fish",
            other
        )),
    }
}

fn generate_bash() -> String {
    r#"_puls() {
    local cur prev opts
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"
    opts="-s --safe --dry-run -r --refresh --history --show-system --no-docker --no-gpu --no-network --auto-scroll --lang --tr -v --verbose --telemetry --compact --no-color --snapshot --watch --watch-count --watch-json --config --prometheus --json-stream --stream-count --record --record-interval --record-max-mb --record-rotations --replay --export-csv --from --to --diff --report --completions -h --help"

    case "${prev}" in
        --lang)
            COMPREPLY=( $(compgen -W "auto en tr fr de es it ru" -- "${cur}") )
            return 0
            ;;
        --completions)
            COMPREPLY=( $(compgen -W "bash zsh fish" -- "${cur}") )
            return 0
            ;;
        --config|--record|--replay|--export-csv|--snapshot|--report|--diff)
            COMPREPLY=( $(compgen -f -- "${cur}") )
            return 0
            ;;
        -r|--refresh|--history|--watch-count|--stream-count|--record-interval|--record-max-mb|--record-rotations|--from|--to|--prometheus)
            return 0
            ;;
    esac

    COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
    return 0
}
complete -F _puls puls
"#
    .to_string()
}

fn generate_zsh() -> String {
    r#"#compdef puls

_puls() {
    _arguments \
        '(-s --safe)'{-s,--safe}'[Enable safe read-only mode]' \
        '--dry-run[Simulate all admin operations without modifying system state]' \
        '(-r --refresh)'{-r,--refresh}'[Refresh rate in milliseconds]:milliseconds:' \
        '--history[History chart length]:size:' \
        '--show-system[Show system processes]' \
        '--no-docker[Disable Docker monitoring]' \
        '--no-gpu[Disable GPU monitoring]' \
        '--no-network[Disable advanced network metrics]' \
        '--auto-scroll[Enable automatic scroll for logs]' \
        '--lang[Interface language]:language:(auto en tr fr de es it ru)' \
        '--tr[Shortcut for Turkish language]' \
        '(-v --verbose)'{-v,--verbose}'[Enable verbose stderr error logging]' \
        '--telemetry[Show initialization telemetry]' \
        '--compact[Start in compact layout mode]' \
        '--no-color[Disable ANSI colors]' \
        '--snapshot[Capture single telemetry snapshot]:path:_files' \
        '--watch[Headless alert watch mode]' \
        '--watch-count[Alert evaluation cycles in --watch mode]:count:' \
        '--watch-json[Emit NDJSON alerts in --watch mode]' \
        '--config[Override config.ini path]:path:_files' \
        '--prometheus[Serve Prometheus /metrics endpoint]:addr:' \
        '--json-stream[Stream continuous NDJSON telemetry frames]' \
        '--stream-count[Number of frames in --json-stream mode]:count:' \
        '--record[Record telemetry frames to JSONL flight log]:file:_files' \
        '--record-interval[Minimum interval between recorded frames in ms]:ms:' \
        '--record-max-mb[Rotate flight log at MB]:mb:' \
        '--record-rotations[Keep N rotated flight log backups]:count:' \
        '--replay[Replay a recorded JSONL flight log offline]:file:_files' \
        '--export-csv[Export --replay frames to CSV]:file:_files' \
        '--from[Filter --export-csv start unix timestamp]:timestamp:' \
        '--to[Filter --export-csv end unix timestamp]:timestamp:' \
        '--diff[Print human-readable diff between two snapshots]:snapshot A:_files:snapshot B:_files' \
        '--report[Generate Markdown health report]:path:_files' \
        '--completions[Generate shell completions]:shell:(bash zsh fish)' \
        '(-h --help)'{-h,--help}'[Print help information]'
}

_puls "$@"
"#
    .to_string()
}

fn generate_fish() -> String {
    r#"complete -c puls -f
complete -c puls -s s -l safe -d 'Enable safe read-only mode'
complete -c puls -l dry-run -d 'Simulate all admin operations without modifying system state'
complete -c puls -s r -l refresh -r -d 'Refresh rate in milliseconds'
complete -c puls -l history -r -d 'History chart length'
complete -c puls -l show-system -d 'Show system processes'
complete -c puls -l no-docker -d 'Disable Docker monitoring'
complete -c puls -l no-gpu -d 'Disable GPU monitoring'
complete -c puls -l no-network -d 'Disable advanced network metrics'
complete -c puls -l auto-scroll -d 'Enable automatic scroll for logs'
complete -c puls -l lang -r -a 'auto en tr fr de es it ru' -d 'Interface language'
complete -c puls -l tr -d 'Shortcut for Turkish language'
complete -c puls -s v -l verbose -d 'Enable verbose stderr error logging'
complete -c puls -l telemetry -d 'Show initialization telemetry'
complete -c puls -l compact -d 'Start in compact layout mode'
complete -c puls -l no-color -d 'Disable ANSI colors'
complete -c puls -l snapshot -rF -d 'Capture single telemetry snapshot'
complete -c puls -l watch -d 'Headless alert watch mode'
complete -c puls -l watch-count -r -d 'Alert evaluation cycles in --watch mode'
complete -c puls -l watch-json -d 'Emit NDJSON alerts in --watch mode'
complete -c puls -l config -rF -d 'Override config.ini path'
complete -c puls -l prometheus -r -d 'Serve Prometheus /metrics endpoint'
complete -c puls -l json-stream -d 'Stream continuous NDJSON telemetry frames'
complete -c puls -l stream-count -r -d 'Number of frames in --json-stream mode'
complete -c puls -l record -rF -d 'Record telemetry frames to JSONL flight log'
complete -c puls -l record-interval -r -d 'Minimum interval between recorded frames in ms'
complete -c puls -l record-max-mb -r -d 'Rotate flight log at MB'
complete -c puls -l record-rotations -r -d 'Keep N rotated flight log backups'
complete -c puls -l replay -rF -d 'Replay a recorded JSONL flight log offline'
complete -c puls -l export-csv -rF -d 'Export --replay frames to CSV'
complete -c puls -l from -r -d 'Filter --export-csv start unix timestamp'
complete -c puls -l to -r -d 'Filter --export-csv end unix timestamp'
complete -c puls -l diff -rF -d 'Print diff between two snapshot JSON files'
complete -c puls -l report -rF -d 'Generate Markdown health report'
complete -c puls -l completions -r -a 'bash zsh fish' -d 'Generate shell completions'
complete -c puls -s h -l help -d 'Print help information'
"#
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_completions_shells() {
        let bash = generate_completions("bash").unwrap();
        assert!(bash.contains("complete -F _puls puls"));
        for flag in [
            "--dry-run",
            "--prometheus",
            "--watch",
            "--completions",
            "--diff",
            "--report",
        ] {
            assert!(bash.contains(flag), "bash missing {}", flag);
        }

        let zsh = generate_completions("ZSH").unwrap();
        assert!(zsh.starts_with("#compdef puls"));
        assert!(zsh.contains("--dry-run"));
        assert!(zsh.contains("--completions"));

        let fish = generate_completions("fish").unwrap();
        assert!(fish.contains("complete -c puls"));
        assert!(fish.contains("-l dry-run"));
        assert!(fish.contains("-l completions"));

        assert!(generate_completions("powershell").is_err());
    }
}

# CLI reference

Generated from release help. Run a command with --help to inspect your installation.

## csx

~~~text
Acyclic zero-lock agent coding CLI

Usage: csx [OPTIONS] <COMMAND>

Commands:
  mem       Explicitly promote local failure evidence
  config    Compile, inspect, synchronize or audit portable config
  ref       import | query | read | check | diff | pin | tombstone
  dep-stub  Local public signatures, optionally filtered by symbol and --version
  mock      record|replay NAME -- COMMAND
  secret    init, put, approve, device, backup, recovery, run, docker, exec, persona, share, hook, wrap, doctor
  permit    Check local OS permissions and the owner preflight policy. No command execution
  deps      Inspect manifest dependency edges or their transitive closure
  ignore    
  track     
  upgrade   Verify and atomically install a signed vc release
  serve     Serve JSON Lines RPC until EOF
  scout     Find verified blocks, callers and policy evidence
  vc        Signed block-graph version control via latticed
  map       Compact cluster & contract map
  tune      Distill offline repository facts
  gc        Sweep stale sessions and unreferenced Micro-VC blobs
  find      Fast deterministic workspace search (replaces Grep)
  read      Read file or block with Auto File Skeleton Header, Symbol Outline, and Hashline gutter
  focus     Single-shot context compiler: target block Hashlines + skeleton + callers + tests + guards
  impact    Show real callers, tests, contracts drift, and dynamic gaps for a symbol or file path
  run       Execute a command with real timeout and semantic log distillation
  graph     Emit compact ASCII/text graph (default) or indexed PNG
  edit      Single-file Hashline range, --after/--before/--append, symbol block edit, or --create with instant <15ms gate
  batch     Raw headers include === ADD_PARAM path#fn "param" default="expr" [scope] === (scope is a path, not a glob). Python positional edits reject *args calls. One quoted operation per stdin line: SUB path old new, MOVE src dst, DELETE path, CREATE path text, APPEND path text. SUB accepts a glob. Also accepts === FOCUS/FIND/READ ===. Zero-Escape Raw Patch (`=== EDIT/AFTER/BEFORE/APPEND/APPEND_IN/SYMBOL/CREATE ===`) OR JSON/JSONL atomic batch
  undo      Roll back latest Micro-VC checkpoint, specific `vc:NNNN`, or surgical `<path>#<symbol>` block
  diff      Show compact CST block-semantic diff for latest or specified Micro-VC checkpoint
  history   List local Micro-VC checkpoints (.lattice/vc/revs.jsonl)
  handoff   Generate verified handoff packet (optionally push to Cortex Nexus)
  resume    Resume from local handoff packet and/or Cortex Nexus delta packet + laws + scope
  hook      Zero-shell native provider hook handler (reads hook JSON from stdin)
  init      Generate provider-specific skills, AGENTS.md, and zero-shell native hooks (agy primary, codex secondary)
  doctor    Verify csx binary, transport tier, sidecars, hook latency (<20ms), and provider versions
  stats     Summarize local opt-in telemetry (.lattice/csx_telemetry.jsonl)
  flow      
  delegate  
  feedback  Log or list structured csx bug/wrong_output/feature/friction feedback
  propose   Verify gates, stage delta to atlasd, and submit a Proof-Carrying Proposal to Cortex Nexus
  schema    Describe available commands and arguments for external hosts
  version   Print version
  help      Print this message or the help of the given subcommand(s)

Options:
      --include-generated  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
  -V, --version            Print version
~~~

## csx mem

~~~text
Explicitly promote local failure evidence

Usage: csx mem [OPTIONS] <COMMAND>

Commands:
  promote  
  help     Print this message or the help of the given subcommand(s)

Options:
      --include-generated  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx mem promote

~~~text
Usage: csx mem promote [OPTIONS] --project <PROJECT>

Options:
      --include-generated  
      --project <PROJECT>  
      --allow-quarantine   
      --key <KEY>          
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx config

~~~text
Compile, inspect, synchronize or audit portable config

Usage: csx config [OPTIONS] [ARGS]...

Arguments:
  [ARGS]...  

Options:
      --include-generated  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx ref

~~~text
import | query | read | check | diff | pin | tombstone

Usage: csx ref [OPTIONS] <ARGS>...

Arguments:
  <ARGS>...  

Options:
      --include-generated  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx dep-stub

~~~text
Local public signatures, optionally filtered by symbol and --version

Usage: csx dep-stub [OPTIONS] <ARGS>...

Arguments:
  <ARGS>...  

Options:
      --include-generated  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx mock

~~~text
record|replay NAME -- COMMAND

Usage: csx mock [OPTIONS] <ARGS>...

Arguments:
  <ARGS>...  

Options:
      --include-generated  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx secret

~~~text
init, put, approve, device, backup, recovery, run, docker, exec, persona, share, hook, wrap, doctor

Usage: csx secret [OPTIONS] <ARGS>...

Arguments:
  <ARGS>...  

Options:
      --include-generated  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx permit

~~~text
Check local OS permissions and the owner preflight policy. No command execution

Usage: csx permit [OPTIONS] [ARGS]...

Arguments:
  [ARGS]...  

Options:
      --include-generated  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx deps

~~~text
Inspect manifest dependency edges or their transitive closure

Usage: csx deps [OPTIONS] [PKG]

Arguments:
  [PKG]  

Options:
      --include-generated  
      --reverse            
      --allow-quarantine   
      --tree               
      --blast              
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx ignore

~~~text
Usage: csx ignore [OPTIONS] <ACTION> [PATTERN]

Arguments:
  <ACTION>   [possible values: add, list, explain]
  [PATTERN]  

Options:
      --include-generated  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx track

~~~text
Usage: csx track [OPTIONS] <PATH>

Arguments:
  <PATH>  

Options:
      --include-generated  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx upgrade

~~~text
Verify and atomically install a signed vc release

Usage: csx upgrade [OPTIONS]

Options:
      --include-generated  
      --url <URL>          
      --allow-quarantine   
      --tag <TAG>          
      --key <KEY>          
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --bin-dir <BIN_DIR>  
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --with-microd        
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx serve

~~~text
Serve JSON Lines RPC until EOF

Usage: csx serve [OPTIONS] --stdio

Options:
      --include-generated  
      --stdio              
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx scout

~~~text
Find verified blocks, callers and policy evidence

Usage: csx scout [OPTIONS] <INTENT>

Arguments:
  <INTENT>  

Options:
      --budget <BUDGET>    [default: 600]
      --include-generated  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx vc

~~~text
Signed block-graph version control via latticed

Usage: csx vc [OPTIONS] <COMMAND>

Commands:
  fork      
  sync      
  pr        
  op        
  revert    
  squash    
  graft     
  explain   
  bisect    
  lane      
  claim     
  tag       Sign a snapshot and publish it with the next push
  release   Publish a tagged bundle or verify and extract it under .lattice/releases
  init      Initialize an offline workline
  undo      Restore the previous snapshot as pending edits on a clean workline
  status    Show the workline, dirty block counts and last verified replicas
  workline  List, create, switch or drop a copy-on-write workline
  rebase    Replay the current workline on a target revision
  blame     Trace the latest semantic edit to each surviving block
  commit    Sign a snapshot and optionally run the local CI gates
  diff      Compare dirty blocks or two worklines or revisions (A..B)
  log       List local ancestry
  push      Publish a signed owner snapshot and sync configured replicas
  pull      Verify and project a remote revision into a clean workline
  stack     Start a proposal chain or display its remaining members
  clone     Fetch owner/repo into an empty directory
  propose   Run an explicit verification command and submit a signed proposal
  ship      Verify, commit and submit one proposal
  merge     Ask Nexus to merge a proposal if its base still matches
  help      Print this message or the help of the given subcommand(s)

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc fork

~~~text
Usage: csx vc fork [OPTIONS] <REPO>

Arguments:
  <REPO>  

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc sync

~~~text
Usage: csx vc sync [OPTIONS]

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc pr

~~~text
Usage: csx vc pr [OPTIONS] <COMMAND>

Commands:
  list     
  approve  
  review   
  comment  
  open     
  help     Print this message or the help of the given subcommand(s)

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc pr list

~~~text
Usage: csx vc pr list [OPTIONS]

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc pr approve

~~~text
Usage: csx vc pr approve [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc pr review

~~~text
Usage: csx vc pr review [OPTIONS] --anchor <ANCHOR> --kind <KIND> <TEXT>

Arguments:
  <TEXT>  

Options:
      --anchor <ANCHOR>              
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --kind <KIND>                  [possible values: intent, question, proposal, counterexample, agreement, state]
      --repo-id <REPO_ID>            
      --line <LINE>                  
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --id <ID>                      
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc pr comment

~~~text
Usage: csx vc pr comment [OPTIONS] <TEXT>

Arguments:
  <TEXT>  

Options:
      --id <ID>                      
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --anchor <ANCHOR>              
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --thread <THREAD>              
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc pr open

~~~text
Usage: csx vc pr open [OPTIONS] --to <TO>

Options:
      --include-generated            
      --project <PROJECT>            
      --to <TO>                      
      --allow-quarantine             
      --issue <ISSUE>                
      --repo-id <REPO_ID>            
  -m, --message <MESSAGE>            [default: "Cross-fork proposal"]
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --verify-cmd <VERIFY_CMD>      [default: true]
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc op

~~~text
Usage: csx vc op [OPTIONS] <ACTION>

Arguments:
  <ACTION>  [possible values: log, undo]

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc revert

~~~text
Usage: csx vc revert [OPTIONS] <REV>

Arguments:
  <REV>  

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc squash

~~~text
Usage: csx vc squash [OPTIONS] [REV]

Arguments:
  [REV]  [default: HEAD~1]

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc graft

~~~text
Usage: csx vc graft [OPTIONS] <REV> <TARGET>

Arguments:
  <REV>     
  <TARGET>  

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc explain

~~~text
Usage: csx vc explain [OPTIONS] <TARGET>

Arguments:
  <TARGET>  

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc bisect

~~~text
Usage: csx vc bisect [OPTIONS] --semantic --cmd <CMD> <GOOD> <BAD>

Arguments:
  <GOOD>  
  <BAD>   

Options:
      --include-generated            
      --project <PROJECT>            
      --semantic                     
      --allow-quarantine             
      --cmd <CMD>                    
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc lane

~~~text
Usage: csx vc lane [OPTIONS] <ACTION> [NAME]

Arguments:
  <ACTION>  [possible values: spawn, list, land, drop]
  [NAME]    

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc claim

~~~text
Usage: csx vc claim [OPTIONS] --lane <LANE> --agent <AGENT> <BLOCK>

Arguments:
  <BLOCK>  

Options:
      --include-generated            
      --lane <LANE>                  
      --project <PROJECT>            
      --agent <AGENT>                
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc tag

~~~text
Sign a snapshot and publish it with the next push

Usage: csx vc tag [OPTIONS] [ACTION] [NAME] [REV]

Arguments:
  [ACTION]  [default: list] [possible values: list, create, verify]
  [NAME]    
  [REV]     

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc release

~~~text
Publish a tagged bundle or verify and extract it under .lattice/releases

Usage: csx vc release [OPTIONS] [ACTION] [TAG]

Arguments:
  [ACTION]  [default: list] [possible values: list, create, fetch]
  [TAG]     

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc init

~~~text
Initialize an offline workline

Usage: csx vc init [OPTIONS]

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc undo

~~~text
Restore the previous snapshot as pending edits on a clean workline

Usage: csx vc undo [OPTIONS]

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc status

~~~text
Show the workline, dirty block counts and last verified replicas

Usage: csx vc status [OPTIONS]

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc workline

~~~text
List, create, switch or drop a copy-on-write workline

Usage: csx vc workline [OPTIONS] [ACTION] [NAME]

Arguments:
  [ACTION]  [default: list] [possible values: list, create, switch, drop]
  [NAME]    

Options:
  -b, --switch                       
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc rebase

~~~text
Replay the current workline on a target revision

Usage: csx vc rebase [OPTIONS] <TARGET>

Arguments:
  <TARGET>  

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc blame

~~~text
Trace the latest semantic edit to each surviving block

Usage: csx vc blame [OPTIONS] <TARGET>

Arguments:
  <TARGET>  

Options:
      --include-generated            
      --project <PROJECT>            
      --semantic                     
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc commit

~~~text
Sign a snapshot and optionally run the local CI gates

Usage: csx vc commit [OPTIONS] --message <MESSAGE>

Options:
      --include-generated            
  -m, --message <MESSAGE>            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --verify-cmd <VERIFY_CMD>      
      --issue <ISSUE>                
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc diff

~~~text
Compare dirty blocks or two worklines or revisions (A..B)

Usage: csx vc diff [OPTIONS] [RANGE]

Arguments:
  [RANGE]  

Options:
      --include-generated            
      --project <PROJECT>            
      --semantic                     
      --allow-quarantine             
      --hunks                        
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --stat                         
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc log

~~~text
List local ancestry

Usage: csx vc log [OPTIONS]

Options:
      --include-generated            
  -n <LIMIT>                         [default: 10]
      --project <PROJECT>            
      --allow-quarantine             
      --path <PATH>                  
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc push

~~~text
Publish a signed owner snapshot and sync configured replicas

Usage: csx vc push [OPTIONS]

Options:
      --include-generated            
      --project <PROJECT>            
      --register                     Retry provider registration after an interrupted first publication
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc pull

~~~text
Verify and project a remote revision into a clean workline

Usage: csx vc pull [OPTIONS]

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc stack

~~~text
Start a proposal chain or display its remaining members

Usage: csx vc stack [OPTIONS]

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc clone

~~~text
Fetch owner/repo into an empty directory

Usage: csx vc clone [OPTIONS] <REPO> [DESTINATION]

Arguments:
  <REPO>         
  [DESTINATION]  

Options:
      --include-generated            
      --project <PROJECT>            
      --sparse <SPARSE>              Project only matching subtrees. Comma-separated or repeated
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc propose

~~~text
Run an explicit verification command and submit a signed proposal

Usage: csx vc propose [OPTIONS] --issue <ISSUE> --verify-cmd <VERIFY_CMD>

Options:
      --include-generated            
  -m, --message <MESSAGE>            Commit the verified edits and leave the proposal pending for explicit review
      --project <PROJECT>            
      --allow-quarantine             
      --issue <ISSUE>                
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --verify-cmd <VERIFY_CMD>      
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc ship

~~~text
Verify, commit and submit one proposal

Usage: csx vc ship [OPTIONS] --message <MESSAGE> --verify-cmd <VERIFY_CMD>

Options:
      --include-generated            
      --project <PROJECT>            
      --why <WHY>                    
      --allow-quarantine             
  -b, --workline <WORKLINE>          
      --repo-id <REPO_ID>            
      --issue <ISSUE>                
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --nx-ship                      
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
  -m, --message <MESSAGE>            
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --verify-cmd <VERIFY_CMD>      
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx vc merge

~~~text
Ask Nexus to merge a proposal if its base still matches

Usage: csx vc merge [OPTIONS] <PROPOSAL_ID>

Arguments:
  <PROPOSAL_ID>  

Options:
      --include-generated            
      --project <PROJECT>            
      --allow-quarantine             
      --repo-id <REPO_ID>            
      --remote <REMOTE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --merge-pubkey <MERGE_PUBKEY>  
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --owner-pubkey <OWNER_PUBKEY>  
      --hashlines                    
      --owner-key <OWNER_KEY>        
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
  -h, --help                         Print help
~~~

## csx map

~~~text
Compact cluster & contract map

Usage: csx map [OPTIONS] [FILTER]

Arguments:
  [FILTER]  

Options:
      --include-generated  
      --visual [<VISUAL>]  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx tune

~~~text
Distill offline repository facts

Usage: csx tune [OPTIONS]

Options:
      --include-generated  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx gc

~~~text
Sweep stale sessions and unreferenced Micro-VC blobs

Usage: csx gc [OPTIONS]

Options:
      --days <DAYS>        [default: 14]
      --include-generated  
      --allow-quarantine   
      --dry-run            
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx find

~~~text
Fast deterministic workspace search (replaces Grep)

Usage: csx find [OPTIONS] <QUERY> [SCOPE_PATH]

Arguments:
  <QUERY>       
  [SCOPE_PATH]  Optional positional directory/file filter (same as --path)

Options:
      --include-generated  
      --semantic           Rank local files through the opt-in microd socket
      --allow-quarantine   
      --path <PATH>        
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --symbol             
      --json               Emit deterministic JSON instead of compact plain text
      --regex              
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --limit <LIMIT>      [default: 40]
  -C, --context <CONTEXT>  Include N Hashline-prefixed surrounding context lines (capped at 30) [default: 0]
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
  -i, --ignore-case        Case-insensitive search
      --ext <EXT>          Comma-separated file extensions filter (e.g. ts,tsx,py)
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -g, --glob <GLOB>        Glob pattern filter on relative paths (e.g. src/**/*.ts)
  -l, --files-only         List matching files with hit counts only
  -h, --help               Print help
~~~

## csx read

~~~text
Read file or block with Auto File Skeleton Header, Symbol Outline, and Hashline gutter

Usage: csx read [OPTIONS] <TARGET>

Arguments:
  <TARGET>  

Options:
      --include-generated  
      --raw                
      --allow-quarantine   
      --key <KEY>          
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --rows <ROWS>        
      --json               Emit deterministic JSON instead of compact plain text
      --lines <LINES>      
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --tail <TAIL>        Read the last N lines of the file with Hashlines
      --force              Bypass Session Witness UNCHANGED suppression
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx focus

~~~text
Single-shot context compiler: target block Hashlines + skeleton + callers + tests + guards

Usage: csx focus [OPTIONS] <TARGET> [SCOPE_PATH]

Arguments:
  <TARGET>      
  [SCOPE_PATH]  

Options:
      --include-generated            
      --with-tests <WITH_TESTS>      [default: true] [possible values: true, false]
      --allow-quarantine             
      --with-callers <WITH_CALLERS>  [default: true] [possible values: true, false]
      --cube                         Gear 3 Multidimensional Cube: include cross-repo contracts & drift (0 extra tokens when false)
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --budget <BUDGET>              
      --json                         Emit deterministic JSON instead of compact plain text
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines                    
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help                         Print help
~~~

## csx impact

~~~text
Show real callers, tests, contracts drift, and dynamic gaps for a symbol or file path

Usage: csx impact [OPTIONS] <TARGET>

Arguments:
  <TARGET>  

Options:
      --include-generated  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx run

~~~text
Execute a command with real timeout and semantic log distillation

Usage: csx run [OPTIONS] <COMMAND>...

Arguments:
  <COMMAND>...  

Options:
      --include-generated        
      --timeout-ms <TIMEOUT_MS>  [default: 120000]
      --allow-quarantine         
      --always-zero              Exit 0 even if inner command fails (default: propagate inner exit code)
      --root <ROOT>              Workspace root directory (defaults to current working directory) [default: .]
      --json                     Emit deterministic JSON instead of compact plain text
      --lean                     Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines                
      --cone [<CONE>]            Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>        Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help                     Print help
~~~

## csx graph

~~~text
Emit compact ASCII/text graph (default) or indexed PNG

Usage: csx graph [OPTIONS] [ACTION]

Arguments:
  [ACTION]  [possible values: sync]

Options:
      --include-generated  
      --mode <MODE>        [default: architecture]
      --allow-quarantine   
      --anchor <ANCHOR>    
      --format <FORMAT>    [default: text]
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --png <PNG>          
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx edit

~~~text
Single-file Hashline range, --after/--before/--append, symbol block edit, or --create with instant <15ms gate

Usage: csx edit [OPTIONS] <PATH>

Arguments:
  <PATH>  

Options:
      --include-generated            
      --range <RANGE>                
      --after <AFTER>                
      --allow-quarantine             
      --before <BEFORE>              
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --symbol <SYMBOL>              
      --append-in <APPEND_IN>        
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --create                       
      --hashlines                    
      --append                       
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --content <CONTENT>            
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --stdin                        
      --content-file <CONTENT_FILE>  
      --verify                       
      --ignore-tombstones            Override active failure tombstone block-hash rejection
  -h, --help                         Print help

Examples:
  csx edit src/lib.rs --range 10:abc..12:def --stdin <<'EOF'
  pub fn ok() -> bool { true }
  EOF
  csx edit src/lib.rs --append --stdin <<'EOF'
  #[cfg(test)] mod tests { ... }
  EOF
~~~

## csx batch

~~~text
Raw headers include === ADD_PARAM path#fn "param" default="expr" [scope] === (scope is a path, not a glob). Python positional edits reject *args calls. One quoted operation per stdin line: SUB path old new, MOVE src dst, DELETE path, CREATE path text, APPEND path text. SUB accepts a glob. Also accepts === FOCUS/FIND/READ ===. Zero-Escape Raw Patch (`=== EDIT/AFTER/BEFORE/APPEND/APPEND_IN/SYMBOL/CREATE ===`) OR JSON/JSONL atomic batch

Usage: csx batch [OPTIONS] [SUB] [PATH] [OLD] [NEW]...

Arguments:
  [SUB] [PATH] [OLD] [NEW]...  SUB PATH OLD NEW [OLD NEW ...] in one transaction

Options:
      --ignore-invariants        
      --include-generated        
      --allow-quarantine         
      --ignore-premises          
      --root <ROOT>              Workspace root directory (defaults to current working directory) [default: .]
      --verify-affected          
      --json                     Emit deterministic JSON instead of compact plain text
      --verify-semantic          Screen semantic changes before publishing any staged file
      --batch-file <BATCH_FILE>  
      --lean                     Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines                
      --verify                   
      --cone [<CONE>]            Dependency hops (0-16), or a symbol for vc clone
      --verify-cmd <VERIFY_CMD>  Optional shell command to verify after applying batch
      --rollback-on-fail         Automatically roll back working tree via Micro-VC if --verify-cmd fails
      --session <SESSION>        Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --ignore-tombstones        Override active failure tombstone block-hash rejection
  -h, --help                     Print help

Zero-Escape Example (no JSON escaping!):
  csx batch <<'EOF'
  === EDIT src/a.rs 10:abc..12:def ===
  pub fn updated() -> &'static str { "no escaping!" }
  === APPEND_IN src/a.rs tests ===
  #[test] fn it_works() {}
  EOF
~~~

## csx undo

~~~text
Roll back latest Micro-VC checkpoint, specific `vc:NNNN`, or surgical `<path>#<symbol>` block

Usage: csx undo [OPTIONS] [TARGET]

Arguments:
  [TARGET]  

Options:
      --include-generated      
      --tombstone <TOMBSTONE>  Record a Failure Tombstone in .lattice/tombstones.json so dead-ends aren't repeated
      --allow-quarantine       
      --root <ROOT>            Workspace root directory (defaults to current working directory) [default: .]
      --json                   Emit deterministic JSON instead of compact plain text
      --lean                   Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines              
      --cone [<CONE>]          Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>      Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help                   Print help
~~~

## csx diff

~~~text
Show compact CST block-semantic diff for latest or specified Micro-VC checkpoint

Usage: csx diff [OPTIONS] [REV]

Arguments:
  [REV]  

Options:
      --git                
      --include-generated  
      --allow-quarantine   
      --semantic           
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx history

~~~text
List local Micro-VC checkpoints (.lattice/vc/revs.jsonl)

Usage: csx history [OPTIONS]

Options:
      --include-generated  
      --limit <LIMIT>      [default: 20]
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx handoff

~~~text
Generate verified handoff packet (optionally push to Cortex Nexus)

Usage: csx handoff [OPTIONS]

Options:
      --include-generated  
      --stdio              Local JSONL mode. Send {} per line, close stdin to exit
      --allow-quarantine   
      --push-nexus         
      --project <PROJECT>  
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --task <TASK>        
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --out <OUT>          
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx resume

~~~text
Resume from local handoff packet and/or Cortex Nexus delta packet + laws + scope

Usage: csx resume [OPTIONS] [ISSUE_KEY]

Arguments:
  [ISSUE_KEY]  

Options:
      --include-generated  
      --project <PROJECT>  
      --allow-quarantine   
      --task <TASK>        
      --from-nexus         
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx hook

~~~text
Zero-shell native provider hook handler (reads hook JSON from stdin)

Usage: csx hook [OPTIONS] <STAGE>

Arguments:
  <STAGE>  

Options:
      --include-generated    
      --provider <PROVIDER>  [default: agy]
      --allow-quarantine     
      --root <ROOT>          Workspace root directory (defaults to current working directory) [default: .]
      --json                 Emit deterministic JSON instead of compact plain text
      --lean                 Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines            
      --cone [<CONE>]        Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>    Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help                 Print help
~~~

## csx init

~~~text
Generate provider-specific skills, AGENTS.md, and zero-shell native hooks (agy primary, codex secondary)

Usage: csx init [OPTIONS]

Options:
      --include-generated    
      --provider <PROVIDER>  [default: agy]
      --allow-quarantine     
      --global               
      --local-exclude        Append generated paths to .git/info/exclude instead of modifying tracked files
      --root <ROOT>          Workspace root directory (defaults to current working directory) [default: .]
      --fleet <FLEET>        Initialize/upgrade every immediate child git repo under this parent directory
      --json                 Emit deterministic JSON instead of compact plain text
      --lean                 Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines            
      --cone [<CONE>]        Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>    Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help                 Print help
~~~

## csx doctor

~~~text
Verify csx binary, transport tier, sidecars, hook latency (<20ms), and provider versions

Usage: csx doctor [OPTIONS]

Options:
      --hygiene                      
      --include-generated            
      --allow-quarantine             
      --tunnel                       
      --project <PROJECT>            
      --root <ROOT>                  Workspace root directory (defaults to current working directory) [default: .]
      --json                         Emit deterministic JSON instead of compact plain text
      --repo-id <REPO_ID>            
      --lean                         Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --remote <REMOTE>              
      --hashlines                    
      --merge-pubkey <MERGE_PUBKEY>  
      --cone [<CONE>]                Dependency hops (0-16), or a symbol for vc clone
      --owner-pubkey <OWNER_PUBKEY>  
      --owner-key <OWNER_KEY>        
      --session <SESSION>            Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --token-file <TOKEN_FILE>      
      --r2-file <R2_FILE>            
      --mirror <MIRROR>              Dedicated absolute bare mirror or https://github.com/owner/name.git
      --provider <PROVIDER>          [default: all]
  -h, --help                         Print help
~~~

## csx stats

~~~text
Summarize local opt-in telemetry (.lattice/csx_telemetry.jsonl)

Usage: csx stats [OPTIONS]

Options:
      --friction             
      --include-generated    
      --allow-quarantine     
      --ingest-usage         
      --report               
      --root <ROOT>          Workspace root directory (defaults to current working directory) [default: .]
      --json                 Emit deterministic JSON instead of compact plain text
      --since <SINCE>        [default: 24h]
      --lean                 Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --provider <PROVIDER>  
      --hashlines            
      --cone [<CONE>]        Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>    Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help                 Print help
~~~

## csx flow

~~~text
Usage: csx flow [OPTIONS] [COMMAND]

Commands:
  pin-path  
  capture   
  patch     
  verify    
  status    
  run       
  help      Print this message or the help of the given subcommand(s)

Options:
      --include-generated  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx flow pin-path

~~~text
Usage: csx flow pin-path [OPTIONS]

Options:
      --include-generated  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx flow capture

~~~text
Usage: csx flow capture [OPTIONS] --last <LAST> --name <NAME>

Options:
      --include-generated  
      --last <LAST>        
      --allow-quarantine   
      --name <NAME>        
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx flow patch

~~~text
Usage: csx flow patch [OPTIONS] <NAME>

Arguments:
  <NAME>  

Options:
      --include-generated  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx flow verify

~~~text
Usage: csx flow verify [OPTIONS] <NAME>

Arguments:
  <NAME>  

Options:
      --dry-run            
      --include-generated  
      --allow-quarantine   
      --set <VALUES>       
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx flow status

~~~text
Usage: csx flow status [OPTIONS] <JOB_ID>

Arguments:
  <JOB_ID>  

Options:
      --include-generated  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx flow run

~~~text
Usage: csx flow run [OPTIONS] <NAME>

Arguments:
  <NAME>  

Options:
      --detach             
      --include-generated  
      --allow-quarantine   
      --set <VALUES>       
      --dry-run            
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx delegate

~~~text
Usage: csx delegate [OPTIONS] <PROMPT>

Arguments:
  <PROMPT>  

Options:
      --include-generated              
      --mode <MODE>                    [default: sub] [possible values: flow, sub, relay]
      --allow-quarantine               
      --detach                         
      --root <ROOT>                    Workspace root directory (defaults to current working directory) [default: .]
      --tier <TIER>                    [default: grunt] [possible values: grunt, peer, opposite-provider]
      --est-turns <EST_TURNS>          [default: 3]
      --json                           Emit deterministic JSON instead of compact plain text
      --lean                           Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --noisy                          
      --auto                           
      --hashlines                      
      --allow-write                    
      --cone [<CONE>]                  Dependency hops (0-16), or a symbol for vc clone
      --read-only                      
      --session <SESSION>              Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --project <PROJECT>              
      --task <TASK>                    
      --model <MODEL>                  
      --effort <EFFORT>                
      --allowed-paths <ALLOWED_PATHS>  
  -h, --help                           Print help
~~~

## csx feedback

~~~text
Log or list structured csx bug/wrong_output/feature/friction feedback

Usage: csx feedback [OPTIONS]

Options:
      --include-generated        
      --kind <KIND>              [default: bug]
      --allow-quarantine         
      --severity <SEVERITY>      [default: P2] [possible values: P0, P1, P2, P3]
      --provider <PROVIDER>      [default: local] [possible values: local, agy, codex, claude]
      --root <ROOT>              Workspace root directory (defaults to current working directory) [default: .]
      --json                     Emit deterministic JSON instead of compact plain text
      --workaround <WORKAROUND>  [default: ""]
      --cmd <CMD>                
      --lean                     Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --detail <DETAIL>          
      --hashlines                
      --cone [<CONE>]            Dependency hops (0-16), or a symbol for vc clone
      --list                     
      --open                     Filter --list to open feedback entries only
      --session <SESSION>        Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --resolve <RESOLVE>        Mark open feedback #<idx> or 'all' as resolved
      --limit <LIMIT>            [default: 20]
      --push-nexus               
      --project <PROJECT>        [default: CLI]
  -h, --help                     Print help
~~~

## csx propose

~~~text
Verify gates, stage delta to atlasd, and submit a Proof-Carrying Proposal to Cortex Nexus

Usage: csx propose [OPTIONS] --project <PROJECT> --repo-id <REPO_ID> --issue <ISSUE>

Options:
      --include-generated          
      --project <PROJECT>          
      --allow-quarantine           
      --repo-id <REPO_ID>          
      --issue <ISSUE>              
      --root <ROOT>                Workspace root directory (defaults to current working directory) [default: .]
      --json                       Emit deterministic JSON instead of compact plain text
      --title <TITLE>              
      --lean                       Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --remote <REMOTE>            
      --hashlines                  
      --proposal-id <PROPOSAL_ID>  
      --base <BASE>                
      --cone [<CONE>]              Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>          Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
      --token <TOKEN>              
      --repo-dir <REPO_DIR>        
      --key <KEY>                  
      --dry-run                    
      --verify-cmd <VERIFY_CMD>    
  -h, --help                       Print help
~~~

## csx schema

~~~text
Describe available commands and arguments for external hosts

Usage: csx schema [OPTIONS]

Options:
      --compact            
      --include-generated  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## csx version

~~~text
Print version

Usage: csx version [OPTIONS]

Options:
      --include-generated  
      --allow-quarantine   
      --root <ROOT>        Workspace root directory (defaults to current working directory) [default: .]
      --json               Emit deterministic JSON instead of compact plain text
      --lean               Discovery for exact SUB edits. Keep source and guards, omit hashline gutters
      --hashlines          
      --cone [<CONE>]      Dependency hops (0-16), or a symbol for vc clone
      --session <SESSION>  Optional session ID for Session Witness Delta Cache (fallback: CSX_SESSION env)
  -h, --help               Print help
~~~

## nx

~~~text
Cortex Nexus CLI — compact zero-escape PM & Knowledge tool

Usage: nx [OPTIONS] <COMMAND>

Commands:
  roadmap    read|graph|blast|planning PROJECT [--field value] [--stdin] [--json]
  milestone  list|create|update|status PROJECT [--field value] [--stdin] [--json]
  inbox      PROJECT [--field value] [--stdin] [--json]
  ws         list|read|write|patch|pin|unpin|link|promote|promote-to-adr|archive|checkpoint|resume PROJECT [--field value] [--stdin] [--json] [alias: mem]
  repo       list|card|query|proposals PROJECT [--field value] [--stdin] [--json]
  plugin     list|toggle|configure|approve|grant|revoke PROJECT [--field value] [--stdin] [--json]
  history    PROJECT [--field value] [--stdin] [--json]
  topic      list|edition|upsert PROJECT [--field value] [--stdin] [--json]
  media      list|upload PROJECT [--field value] [--stdin] [--json]
  relay      links|start|ask|reply|status|collect PROJECT [--field value] [--stdin] [--json]
  login      Authenticate and enroll this macOS device
  auth       Manage zero-leak Nexus authentication
  boot       1-shot project/issue context compiler (overview + delta packet + inbox + handoff)
  search     
  brain      
  issues     Compact 1-line-per-issue list
  issue      Read, create, update, relation, claim, comment, deliver, or close an issue
  doc        Read, list, write, or patch Knowledge Hub documents (with auto-CAS & Witness cache)
  ship       Compound Fused Closer: claim + deliver + complete + milestone(s) + checkpoint in 1 call
  call       Universal caller for Nexus tools and plugins
  version    Print version
  help       Print this message or the help of the given subcommand(s)

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json               Emit structured JSON instead of compact plain text
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
  -V, --version            Print version
~~~

## nx roadmap

~~~text
read|graph|blast|planning PROJECT [--field value] [--stdin] [--json]

Usage: nx roadmap [OPTIONS] <ARGS>...

Arguments:
  <ARGS>...  

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json               Emit structured JSON instead of compact plain text
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx milestone

~~~text
list|create|update|status PROJECT [--field value] [--stdin] [--json]

Usage: nx milestone [OPTIONS] <ARGS>...

Arguments:
  <ARGS>...  

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json               Emit structured JSON instead of compact plain text
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx inbox

~~~text
PROJECT [--field value] [--stdin] [--json]

Usage: nx inbox [OPTIONS] <ARGS>...

Arguments:
  <ARGS>...  

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json               Emit structured JSON instead of compact plain text
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx ws

~~~text
list|read|write|patch|pin|unpin|link|promote|promote-to-adr|archive|checkpoint|resume PROJECT [--field value] [--stdin] [--json]

Usage: nx ws [OPTIONS] <ARGS>...

Arguments:
  <ARGS>...  

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json               Emit structured JSON instead of compact plain text
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx repo

~~~text
list|card|query|proposals PROJECT [--field value] [--stdin] [--json]

Usage: nx repo [OPTIONS] <ARGS>...

Arguments:
  <ARGS>...  

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json               Emit structured JSON instead of compact plain text
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx plugin

~~~text
list|toggle|configure|approve|grant|revoke PROJECT [--field value] [--stdin] [--json]

Usage: nx plugin [OPTIONS] <ARGS>...

Arguments:
  <ARGS>...  

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json               Emit structured JSON instead of compact plain text
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx history

~~~text
PROJECT [--field value] [--stdin] [--json]

Usage: nx history [OPTIONS] <ARGS>...

Arguments:
  <ARGS>...  

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json               Emit structured JSON instead of compact plain text
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx topic

~~~text
list|edition|upsert PROJECT [--field value] [--stdin] [--json]

Usage: nx topic [OPTIONS] <ARGS>...

Arguments:
  <ARGS>...  

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json               Emit structured JSON instead of compact plain text
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx media

~~~text
list|upload PROJECT [--field value] [--stdin] [--json]

Usage: nx media [OPTIONS] <ARGS>...

Arguments:
  <ARGS>...  

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json               Emit structured JSON instead of compact plain text
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx relay

~~~text
links|start|ask|reply|status|collect PROJECT [--field value] [--stdin] [--json]

Usage: nx relay [OPTIONS] <ARGS>...

Arguments:
  <ARGS>...  

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json               Emit structured JSON instead of compact plain text
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx login

~~~text
Authenticate and enroll this macOS device

Usage: nx login [OPTIONS]

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --url <URL>          [default: http://127.0.0.1:8787]
      --json               Emit structured JSON instead of compact plain text
      --token-stdin        
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx auth

~~~text
Manage zero-leak Nexus authentication

Usage: nx auth [OPTIONS] <COMMAND>

Commands:
  login   Save Nexus URL & token from stdin to 0600 config file and verify via nexus_scope
  status  Verify active auth source without printing secrets
  help    Print this message or the help of the given subcommand(s)

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json               Emit structured JSON instead of compact plain text
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx auth login

~~~text
Save Nexus URL & token from stdin to 0600 config file and verify via nexus_scope

Usage: nx auth login [OPTIONS]

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --url <URL>          [default: http://127.0.0.1:8787]
      --json               Emit structured JSON instead of compact plain text
      --token-stdin        
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx auth status

~~~text
Verify active auth source without printing secrets

Usage: nx auth status [OPTIONS]

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json               Emit structured JSON instead of compact plain text
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx boot

~~~text
1-shot project/issue context compiler (overview + delta packet + inbox + handoff)

Usage: nx boot [OPTIONS] <PROJECT> [ISSUE]

Arguments:
  <PROJECT>  
  [ISSUE]    

Options:
      --focus <FOCUS>      
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json               Emit structured JSON instead of compact plain text
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx search

~~~text
Usage: nx search [OPTIONS] <PROJECT> <QUERY>

Arguments:
  <PROJECT>  
  <QUERY>    

Options:
      --domain <DOMAIN>    [default: all] [possible values: all, work, memory, knowledge, workspace_page, topic, brain, project_hub, history_message]
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json               Emit structured JSON instead of compact plain text
      --limit <LIMIT>      [default: 15]
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx brain

~~~text
Usage: nx brain [OPTIONS] <PROJECT> [BRAIN_KEY]

Arguments:
  <PROJECT>    
  [BRAIN_KEY]  

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json               Emit structured JSON instead of compact plain text
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx issues

~~~text
Compact 1-line-per-issue list

Usage: nx issues [OPTIONS] <PROJECT>

Arguments:
  <PROJECT>  

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --status <STATUS>    
      --json               Emit structured JSON instead of compact plain text
      --subprojects        
      --limit <LIMIT>      [default: 30]
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx issue

~~~text
Read, create, update, relation, claim, comment, deliver, or close an issue

Usage: nx issue [OPTIONS] <ARGS>...

Arguments:
  <ARGS>...  Issue key (e.g. CLI-33) or action: get|create|update|relation|claim|comment|deliver|close

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json               Emit structured JSON instead of compact plain text
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx doc

~~~text
Read, list, write, or patch Knowledge Hub documents (with auto-CAS & Witness cache)

Usage: nx doc [OPTIONS] <ARGS>...

Arguments:
  <ARGS>...  `PROJECT`, `list PROJECT`, `PROJECT/page_key`, or `PROJECT/page_key write|patch ...`

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json               Emit structured JSON instead of compact plain text
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx ship

~~~text
Compound Fused Closer: claim + deliver + complete + milestone(s) + checkpoint in 1 call

Usage: nx ship [OPTIONS] <ISSUE_KEY>

Arguments:
  <ISSUE_KEY>  

Options:
      --project <PROJECT>
          
      --root <ROOT>
          Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json
          Emit structured JSON instead of compact plain text
      --milestone <MILESTONE>
          
      --parent-milestone <PARENT_MILESTONE>
          
      --session <SESSION>
          Optional session ID for witness delta suppression
      --parent-project <PARENT_PROJECT>
          [default: DEVS]
      --checkpoint <CHECKPOINT>
          
      --summary <SUMMARY>
          
      --summary-stdin
          
      --no-evidence
          
      --decision <DECISION>
          
      --gotcha <GOTCHA>
          
  -h, --help
          Print help
~~~

## nx call

~~~text
Universal caller for Nexus tools and plugins

Usage: nx call [OPTIONS] <TOOL> [JSON_ARGS]

Arguments:
  <TOOL>       
  [JSON_ARGS]  

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --stdin              
      --json               Emit structured JSON instead of compact plain text
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## nx version

~~~text
Print version

Usage: nx version [OPTIONS]

Options:
      --root <ROOT>        Workspace root (for witness/fingerprint/handoff state) [default: .]
      --json               Emit structured JSON instead of compact plain text
      --session <SESSION>  Optional session ID for witness delta suppression
  -h, --help               Print help
~~~

## cortexgate

~~~text
Usage: cortexgate [OPTIONS] <COMMAND>

Commands:
  plugin     
  setup      Install a signed distribution
  upgrade    Replace an existing installation after checking every artifact
  uninstall  
  backup     
  restore    
  status     
  doctor     
  calibrate  Print an approval-only calibration draft
  demo       
  help       Print this message or the help of the given subcommand(s)

Options:
      --dry-run  
  -h, --help     Print help
  -V, --version  Print version
~~~

## cortexgate plugin

~~~text
Usage: cortexgate plugin [OPTIONS] <COMMAND>

Commands:
  install    
  status     
  uninstall  
  help       Print this message or the help of the given subcommand(s)

Options:
      --dry-run  
  -h, --help     Print help
~~~

## cortexgate plugin install

~~~text
Usage: cortexgate plugin install [OPTIONS] <PLUGIN_ID>

Arguments:
  <PLUGIN_ID>  

Options:
      --dry-run  
  -h, --help     Print help
~~~

## cortexgate plugin status

~~~text
Usage: cortexgate plugin status [OPTIONS] <PLUGIN_ID>

Arguments:
  <PLUGIN_ID>  

Options:
      --dry-run  
  -h, --help     Print help
~~~

## cortexgate plugin uninstall

~~~text
Usage: cortexgate plugin uninstall [OPTIONS] <PLUGIN_ID>

Arguments:
  <PLUGIN_ID>  

Options:
      --dry-run  
  -h, --help     Print help
~~~

## cortexgate setup

~~~text
Install a signed distribution

Usage: cortexgate setup [OPTIONS] [SCOPE]

Arguments:
  [SCOPE]  [possible values: providers]

Options:
      --enable-permit                  Enable owner-confirmed OS preflight only
      --profile <PROFILE>              [possible values: cli, full, team]
      --url <URL>                      
      --tag <TAG>                      
      --non-interactive                
      --postgres-file <POSTGRES_FILE>  Use a private file containing a PostgreSQL connection URL instead of Docker
      --team-url <TEAM_URL>            
      --device <DEVICE>                
      --sas <SAS>                      
      --identity <IDENTITY>            Existing macOS signing certificate SHA-1 fingerprint
      --dry-run                        
  -h, --help                           Print help
~~~

## cortexgate upgrade

~~~text
Replace an existing installation after checking every artifact

Usage: cortexgate upgrade [OPTIONS] [SCOPE]

Arguments:
  [SCOPE]  [possible values: providers]

Options:
      --enable-permit                  Enable owner-confirmed OS preflight only
      --profile <PROFILE>              [possible values: cli, full, team]
      --url <URL>                      
      --tag <TAG>                      
      --non-interactive                
      --postgres-file <POSTGRES_FILE>  Use a private file containing a PostgreSQL connection URL instead of Docker
      --team-url <TEAM_URL>            
      --device <DEVICE>                
      --sas <SAS>                      
      --identity <IDENTITY>            Existing macOS signing certificate SHA-1 fingerprint
      --dry-run                        
  -h, --help                           Print help
~~~

## cortexgate uninstall

~~~text
Usage: cortexgate uninstall [OPTIONS]

Options:
      --restore-providers  
      --dry-run            
  -h, --help               Print help
~~~

## cortexgate backup

~~~text
Usage: cortexgate backup [OPTIONS]

Options:
      --dry-run  
  -h, --help     Print help
~~~

## cortexgate restore

~~~text
Usage: cortexgate restore [OPTIONS] <SNAPSHOT>

Arguments:
  <SNAPSHOT>  

Options:
      --dry-run  
  -h, --help     Print help
~~~

## cortexgate status

~~~text
Usage: cortexgate status [OPTIONS]

Options:
      --network  
      --dry-run  
  -h, --help     Print help
~~~

## cortexgate doctor

~~~text
Usage: cortexgate doctor [OPTIONS]

Options:
      --report          
      --verify-plugins  
      --dry-run         
  -h, --help            Print help
~~~

## cortexgate calibrate

~~~text
Print an approval-only calibration draft

Usage: cortexgate calibrate [OPTIONS]

Options:
      --copy     
      --dry-run  
  -h, --help     Print help
~~~

## cortexgate demo

~~~text
Usage: cortexgate demo [OPTIONS]

Options:
      --dry-run  
  -h, --help     Print help
~~~

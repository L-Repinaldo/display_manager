#!/usr/bin/env bash
set -euo pipefail
action="${1:-}"
if [[ "$action" == list ]]; then exec hyprctl -j monitors all; fi
mode="${2:-}"; source="${3:-}"; destination="${4:-}"
[[ "$mode" == extend || "$mode" == mirror ]] || { echo 'Modo inválido' >&2; exit 2; }
[[ -n "$destination" ]] || { echo 'Caminho de saída obrigatório' >&2; exit 2; }
json="$(hyprctl -j monitors all)" || { echo 'Falha ao consultar monitores' >&2; exit 1; }
parent="$(dirname -- "$destination")"
[[ -d "$parent" ]] || { echo "Diretório de saída não existe: $parent" >&2; exit 1; }
tmp="$(mktemp "$parent/.display-manager.XXXXXX")"
trap 'rm -f -- "$tmp"' EXIT
python3 - "$json" "$mode" "$source" "$tmp" <<'PY'
import json,sys
monitors=json.loads(sys.argv[1]); mode,source,path=sys.argv[2:]
if not isinstance(monitors,list): raise ValueError('Resposta de monitores inválida')
names=[]
for monitor in monitors:
    name=monitor.get('name')
    if not isinstance(name,str) or not name: raise ValueError('Monitor sem nome válido')
    if not monitor.get('disabled',False): names.append(name)
if not names: raise ValueError('Nenhum monitor disponível')
if len(names)!=len(set(names)): raise ValueError('Identificadores de monitor duplicados')
if mode=='mirror' and (source not in names or len(names)<2): raise ValueError('Origem inválida ou monitor de destino ausente')
def quote(s):
    return '"'+s.replace('\\','\\\\').replace('"','\\"').replace('\n','\\n').replace('\r','\\r').replace('\t','\\t')+'"'
lines=[]
for name in sorted(names):
    lines += ['hl.monitor({', f'    output = {quote(name)},', '    mode = "preferred",', '    position = "auto",', '    scale = "auto",']
    if mode=='mirror' and name!=source: lines.append(f'    mirror = {quote(source)},')
    lines.append('})\n')
open(path,'w',encoding='utf-8').write('\n'.join(lines))
PY
if [[ -e "$destination" ]]; then chmod --reference="$destination" "$tmp"; else chmod 644 "$tmp"; fi
mv -f -- "$tmp" "$destination"
trap - EXIT
printf '%s\n' "$destination"

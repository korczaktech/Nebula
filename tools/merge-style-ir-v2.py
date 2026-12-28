#!/usr/bin/env python3
"""Combina documentos NSL Style-IR v2 de bindings de um mesmo documento NML."""
from __future__ import annotations
import argparse
from pathlib import Path

BASE = {"N": 7, "P": 8}
SPECIAL = {"C", "D", "T", "R", "L", "Y", "A", "S", "B", "F", "M", "Q"}
SPECIAL_FIELDS = {"C": 4, "D": 5, "T": 6, "R": 4, "L": 5, "Y": 5, "A": 5, "S": 6, "B": 6, "F": 4, "M": 5, "Q": 5}

def parse(path: Path):
    lines = [line for line in path.read_text(encoding="utf-8").splitlines() if line]
    if not lines:
        raise ValueError(f"{path}: documento vazio")
    head = lines[0].split("|")
    if len(head) != 4 or head[:2] != ["NSL-STYLE-IR", "2"]:
        raise ValueError(f"{path}: esperado cabeçalho Style-IR v2")
    node_count, prop_count = int(head[2]), int(head[3])
    nodes, props, special = [], [], []
    footer = None
    for line in lines[1:]:
        fields = line.split("|")
        kind = fields[0]
        if kind == "N":
            if len(fields) != BASE["N"]:
                raise ValueError(f"{path}: registro N inválido")
            nodes.append(fields)
        elif kind == "P":
            if len(fields) != BASE["P"]:
                raise ValueError(f"{path}: registro P inválido")
            props.append(fields)
        elif kind in SPECIAL:
            if kind == "X":
                raise ValueError(f"{path}: rodapé duplicado")
            special.append(fields)
        elif kind == "X":
            if len(fields) != 3 or fields[1] != "END":
                raise ValueError(f"{path}: rodapé inválido")
            footer = int(fields[2])
        else:
            raise ValueError(f"{path}: registro desconhecido {kind!r}")
    if len(nodes) != node_count or len(props) != prop_count:
        raise ValueError(f"{path}: contagens do cabeçalho não correspondem aos registros")
    if footer is None or footer != len(special):
        raise ValueError(f"{path}: contagem de registros especializados inválida")
    ids = [int(n[2]) for n in nodes]
    if any(value == 0 for value in ids) or len(ids) != len(set(ids)):
        raise ValueError(f"{path}: element_id nulo ou duplicado")
    node_ids = {int(n[1]) for n in nodes}
    property_owner = {}
    for node in nodes:
        node_id, start, count = int(node[1]), int(node[5]), int(node[6])
        if start > len(props) or count > len(props) - start:
            raise ValueError(f"{path}: faixa de propriedades fora dos limites")
        for index in range(start, start + count):
            if index in property_owner:
                raise ValueError(f"{path}: faixas de propriedades sobrepostas")
            property_owner[index] = node_id
    if set(property_owner) != set(range(len(props))):
        raise ValueError(f"{path}: propriedades fora das faixas declaradas")
    for index, prop in enumerate(props):
        if int(prop[1]) not in node_ids or property_owner[index] != int(prop[1]):
            raise ValueError(f"{path}: propriedade sem nó proprietário válido")
    for record in special:
        kind = record[0]
        if len(record) != SPECIAL_FIELDS[kind]:
            raise ValueError(f"{path}: quantidade de campos inválida no registro {kind}")
        node_id, property_index = int(record[1]), int(record[2])
        if (node_id == 0) != (property_index == 0):
            raise ValueError(f"{path}: referência especializada reservada deve ser 0|0")
        if node_id != 0:
            if node_id not in node_ids or property_index >= len(props):
                raise ValueError(f"{path}: registro especializado aponta para nó/propriedade inexistente")
            if property_owner[property_index] != node_id:
                raise ValueError(f"{path}: registro especializado não pertence ao nó/propriedade")
    return nodes, props, special

def merge(inputs: list[Path]) -> str:
    all_nodes, all_props, all_special = [], [], []
    used_elements = set()
    next_node_id = 1
    property_offset = 0
    global_special_seen = set()
    for path in inputs:
        nodes, props, special = parse(path)
        remap = {}
        for node in nodes:
            old_id = int(node[1])
            element_id = int(node[2])
            if element_id in used_elements:
                raise ValueError(f"element_id duplicado entre bindings: {element_id}")
            used_elements.add(element_id)
            remap[old_id] = next_node_id
            node[1] = str(next_node_id)
            node[5] = str(int(node[5]) + property_offset)
            all_nodes.append(node)
            next_node_id += 1
        for prop in props:
            if int(prop[1]) not in remap:
                raise ValueError(f"{path}: propriedade aponta para node_id inexistente")
            prop[1] = str(remap[int(prop[1])])
            all_props.append(prop)
        for record in special:
            if len(record) < 3:
                raise ValueError(f"{path}: registro especializado incompleto")
            old_node = int(record[1])
            old_prop = int(record[2])
            if old_node == 0 and old_prop == 0:
                global_key = tuple(record)
                if global_key in global_special_seen:
                    continue
                global_special_seen.add(global_key)
            else:
                if old_node not in remap:
                    raise ValueError(f"{path}: registro especializado aponta para nó inexistente")
                record[1] = str(remap[old_node])
                record[2] = str(old_prop + property_offset)
            all_special.append(record)
        property_offset += len(props)
    out = [f"NSL-STYLE-IR|2|{len(all_nodes)}|{len(all_props)}"]
    out.extend("|".join(n) for n in all_nodes)
    out.extend("|".join(p) for p in all_props)
    out.extend("|".join(s) for s in all_special)
    out.append(f"X|END|{len(all_special)}")
    return "\n".join(out) + "\n"

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("-o", "--output", required=True, type=Path)
    parser.add_argument("inputs", nargs="+", type=Path)
    args = parser.parse_args()
    result = merge(args.inputs)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(result, encoding="utf-8", newline="\n")
    print(f"Style-IR v2 combinada: {args.output}")

if __name__ == "__main__":
    main()

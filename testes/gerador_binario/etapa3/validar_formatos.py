#!/usr/bin/env python3
"""Valida estruturalmente os artefatos binarios emitidos pelos testes Nebula."""
from pathlib import Path
import shutil
import struct
import subprocess
import sys

PREFIX = Path("/tmp/nebula-etapa3-")
FORMATS = {
    "elf64-x64":  (62, "elf"),
    "elf64-arm64": (183, "elf"),
    "pe64-x64": (0x8664, "pe"),
    "pe64-arm64": (0xAA64, "pe"),
    "macho-x64": (0x01000007, "macho"),
    "macho-arm64": (0x0100000C, "macho"),
    "wasm": (0, "wasm"),
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def load_artifact(name):
    source = PREFIX.with_name(PREFIX.name + name + ".hex")
    target = PREFIX.with_name(PREFIX.name + name + ".bin")
    require(source.is_file(), f"artefato ausente: {source}")
    raw = bytes.fromhex(source.read_text(encoding="ascii").strip())
    require(raw, f"artefato vazio: {name}")
    target.write_bytes(raw)
    return raw, target


def validate_elf(data, machine):
    require(len(data) >= 64, "ELF truncado")
    require(data[:4] == b"\x7fELF" and data[4] == 2 and data[5] == 1, "identificacao ELF64 invalida")
    fields = struct.unpack_from("<HHIQQQIHHHHHH", data, 16)
    etype, arch, version, entry, phoff, shoff, flags, ehsize, phentsize, phnum, shentsize, shnum, shstr = fields
    require(etype == 2 and arch == machine and version == 1, "cabecalho ELF nao e executavel para a arquitetura esperada")
    require(ehsize == 64 and phoff == 64 and phentsize == 56 and phnum == 4, "tabela ELF program-header invalida")
    require(phoff + phentsize * phnum <= len(data), "program headers ELF truncados")
    entry_executable = False
    for index in range(phnum):
        p_type, p_flags, offset, vaddr, paddr, filesz, memsz, align = struct.unpack_from("<IIQQQQQQ", data, phoff + index * phentsize)
        require(p_type == 1, f"segmento ELF {index} nao e PT_LOAD")
        require(offset + filesz <= len(data), f"segmento ELF {index} ultrapassa o arquivo")
        require(memsz >= filesz, f"segmento ELF {index} tem memsz menor que filesz")
        require(align > 0 and align & (align - 1) == 0, f"alinhamento ELF invalido no segmento {index}")
        require(offset % align == vaddr % align, f"offset e endereco ELF desalinhados no segmento {index}")
        if p_flags & 1 and vaddr <= entry < vaddr + memsz:
            entry_executable = True
    require(entry_executable, "entry point ELF nao pertence a segmento executavel")


def validate_pe(data, machine):
    require(len(data) >= 512 and data[:2] == b"MZ", "cabecalho DOS/PE ausente")
    peoff = struct.unpack_from("<I", data, 0x3C)[0]
    require(peoff == 128 and data[peoff:peoff + 4] == b"PE\x00\x00", "assinatura PE invalida")
    arch, count, timestamp, symptr, symbols, optsize, characteristics = struct.unpack_from("<HHIIIHH", data, peoff + 4)
    require(arch == machine and count == 4 and optsize == 240, "COFF/arquitetura PE invalida")
    opt = peoff + 24
    require(struct.unpack_from("<H", data, opt)[0] == 0x20B, "Optional Header nao e PE32+")
    entry = struct.unpack_from("<I", data, opt + 16)[0]
    section_align, file_align = struct.unpack_from("<II", data, opt + 32)
    image_size, headers_size = struct.unpack_from("<II", data, opt + 56)
    require(section_align == 4096 and file_align == 512, "alinhamentos PE inesperados")
    require(headers_size % file_align == 0 and headers_size <= len(data), "SizeOfHeaders PE invalido")
    require(image_size >= section_align and image_size % section_align == 0, "SizeOfImage PE invalido")
    table = opt + optsize
    require(table + count * 40 <= headers_size, "tabela de secoes PE truncada")
    entry_ok = False
    names = set()
    for index in range(count):
        row = struct.unpack_from("<8sIIIIIIHHI", data, table + index * 40)
        name, vsize, va, rawsize, rawptr, relptr, lineptr, nrel, nline, flags = row
        name = name.rstrip(b"\x00")
        require(name in (b".text", b".rodata", b".data", b".bss"), "nome de secao PE nao suportado")
        require(name not in names, "secao PE duplicada")
        names.add(name)
        require(va % section_align == 0, f"VirtualAddress PE invalido em {name!r}")
        require(va + vsize <= image_size, f"secao PE fora de SizeOfImage: {name!r}")
        if rawsize:
            require(rawptr % file_align == 0 and rawsize % file_align == 0, f"alinhamento raw PE invalido em {name!r}")
            require(rawptr + rawsize <= len(data), f"secao PE fora do arquivo: {name!r}")
        else:
            require(rawptr == 0, f"BSS PE deve ter PointerToRawData zero: {name!r}")
        if flags & 0x20000000 and va <= entry < va + vsize:
            entry_ok = True
        if name == b".bss":
            require(rawsize == 0 and flags & 0x80, "BSS PE deve ser nao inicializada")
    require(names == {b".text", b".rodata", b".data", b".bss"}, "faltam secoes padrao PE")
    require(entry_ok, "entry point PE nao pertence a secao executavel")


def validate_macho(data, machine):
    require(len(data) >= 32 and data[:4] == b"\xcf\xfa\xed\xfe", "magic Mach-O 64 invalido")
    magic, cpu, subtype, filetype, ncmds, sizeofcmds, flags, reserved = struct.unpack_from("<IiiIIIII", data, 0)
    require(cpu == machine, f"CPU Mach-O invalida: {cpu:#x}, esperado {machine:#x}")
    require(filetype == 2, f"filetype Mach-O invalido: {filetype}")
    require(ncmds == 7, f"quantidade de load commands Mach-O invalida: {ncmds}")
    require(sizeofcmds == 688, f"sizeofcmds Mach-O invalido: {sizeofcmds}")
    cursor = 32
    segments = []
    entryoff = None
    for _ in range(ncmds):
        cmd, cmdsize = struct.unpack_from("<II", data, cursor)
        require(cmdsize >= 8 and cursor + cmdsize <= 32 + sizeofcmds, "load command Mach-O truncado")
        if cmd == 0x19:
            require(cmdsize == 152, "LC_SEGMENT_64 inesperado")
            segname = data[cursor + 8:cursor + 24].rstrip(b"\x00")
            vmaddr, vmsize, fileoff, filesize, maxprot, initprot, nsects, segflags = struct.unpack_from("<QQQQiiII", data, cursor + 24)
            require(nsects == 1, "cada segmento Mach-O deve conter uma secao")
            require(fileoff + filesize <= len(data), "segmento Mach-O ultrapassa arquivo")
            require(vmsize >= filesize, "vmsize Mach-O menor que filesize")
            sectname = data[cursor + 72:cursor + 88].rstrip(b"\x00")
            section_segname = data[cursor + 88:cursor + 104].rstrip(b"\x00")
            section_addr, section_size, section_offset, section_align, reloff, nreloc, section_flags, reserved1, reserved2, reserved3 = struct.unpack_from("<QQIIIIIIII", data, cursor + 104)
            require(section_segname == segname, f"segname da secao Mach-O nao corresponde ao segmento: {section_segname!r} != {segname!r}")
            require(section_addr >= vmaddr and section_addr + section_size <= vmaddr + vmsize, "endereco da secao Mach-O fora do segmento")
            require(section_align <= 12, "alinhamento da secao Mach-O invalido")
            if section_flags & 0xFF == 1:
                require(section_offset == 0, "secao zerofill Mach-O deve ter offset zero")
            else:
                require(section_offset + section_size <= len(data), "secao Mach-O ultrapassa arquivo")
                require(section_offset == fileoff + (section_addr - vmaddr), "offset da secao Mach-O nao corresponde ao segmento")
            segments.append((segname, vmaddr, vmsize, fileoff, filesize, initprot, sectname, section_addr, section_size, section_offset, section_flags))
        elif cmd == 0x0E:
            require(cmdsize == 32 and struct.unpack_from("<I", data, cursor + 8)[0] == 12, "LC_LOAD_DYLINKER invalido")
            dylinker = data[cursor + 12:cursor + cmdsize].split(b"\x00", 1)[0]
            require(dylinker == b"/usr/lib/dyld", "caminho de dyld inesperado")
        elif cmd == 0x32:
            require(cmdsize == 24, "LC_BUILD_VERSION invalido")
            platform, minos, sdk, ntools = struct.unpack_from("<IIII", data, cursor + 8)
            require(platform == 1 and minos >= 0x000B0000 and ntools == 0, "target de build Mach-O invalido")
        elif cmd == 0x80000028:
            require(cmdsize == 24, "LC_MAIN invalido")
            entryoff = struct.unpack_from("<Q", data, cursor + 8)[0]
        else:
            raise ValueError(f"load command Mach-O desconhecido: {cmd:#x}")
        cursor += cmdsize
    require(cursor == 32 + sizeofcmds, "sizeofcmds Mach-O nao corresponde aos comandos")
    require(entryoff is not None, "LC_MAIN ausente")
    require(segments and segments[0][0] == b"__TEXT" and segments[0][3] == 0, "__TEXT deve mapear cabecalho e load commands")
    text = segments[0]
    require(text[3] <= entryoff < text[3] + text[4] and text[5] & 4, "entryoff Mach-O fora de __TEXT executavel")
    require({s[0] for s in segments} == {b"__TEXT", b"__DATA_CONST", b"__DATA", b"__BSS"}, "segmentos padrao Mach-O ausentes")
    require({s[6] for s in segments} == {b"__text", b"__const", b"__data", b"__bss"}, "secoes Mach-O ausentes")
    require(segments[0][9] == entryoff and segments[0][10] == 0, "offset da secao __text nao corresponde ao entry point")


def read_leb(data, pos):
    value = 0
    shift = 0
    while True:
        require(pos < len(data), "LEB128 truncado")
        byte = data[pos]
        pos += 1
        value |= (byte & 0x7F) << shift
        if not byte & 0x80:
            return value, pos
        shift += 7
        require(shift <= 35, "LEB128 excede limite")


def validate_wasm(data):
    require(data[:8] == b"\x00asm\x01\x00\x00\x00", "magic/versao WASM invalida")
    sections = {}
    pos = 8
    while pos < len(data):
        sid = data[pos]
        pos += 1
        size, pos = read_leb(data, pos)
        end = pos + size
        require(end <= len(data), "secao WASM truncada")
        require(sid not in sections, "secao WASM duplicada")
        sections[sid] = data[pos:end]
        pos = end
    require(set(sections) == {1, 3, 7, 10}, "secoes WASM esperadas ausentes")
    types = sections[1]
    count, p = read_leb(types, 0)
    require(count == 1 and types[p] == 0x60, "tipo de funcao WASM invalido")
    p += 1
    params, p = read_leb(types, p)
    results, p = read_leb(types, p)
    require(params == 0 and results == 0 and p == len(types), "assinatura WASM inesperada")
    funcs = sections[3]
    count, p = read_leb(funcs, 0)
    require(count == 2, "quantidade de funcoes WASM incorreta")
    for _ in range(count):
        typeidx, p = read_leb(funcs, p)
        require(typeidx == 0, "indice de tipo WASM invalido")
    require(p == len(funcs), "secao Function WASM possui bytes extras")
    exports = sections[7]
    count, p = read_leb(exports, 0)
    require(count == 1, "exportacao WASM ausente")
    name_len, p = read_leb(exports, p)
    name = exports[p:p + name_len]
    p += name_len
    kind = exports[p]
    p += 1
    index, p = read_leb(exports, p)
    require(name == b"_start" and kind == 0 and index == 0 and p == len(exports), "exportacao _start WASM invalida")
    code = sections[10]
    count, p = read_leb(code, 0)
    require(count == 2, "quantidade de corpos WASM incorreta")
    for _ in range(count):
        body_size, p = read_leb(code, p)
        body = code[p:p + body_size]
        require(len(body) == body_size and body == b"\x00\x0b", "corpo WASM nao e funcao vazia valida")
        p += body_size
    require(p == len(code), "secao Code WASM possui bytes extras")


def external_check(path, kind):
    if kind == "elf" and shutil.which("readelf"):
        result = subprocess.run(["readelf", "-h", "-l", str(path)], capture_output=True, text=True)
        require(result.returncode == 0, f"readelf rejeitou {path.name}: {result.stderr}")
    if kind in ("pe", "macho") and shutil.which("file"):
        result = subprocess.run(["file", str(path)], capture_output=True, text=True)
        require(result.returncode == 0 and "data" not in result.stdout.lower(), f"file nao reconheceu {path.name}: {result.stdout}")
    if kind == "wasm":
        if shutil.which("wasm-validate"):
            result = subprocess.run(["wasm-validate", str(path)], capture_output=True, text=True)
            require(result.returncode == 0, f"wasm-validate rejeitou {path.name}: {result.stderr}")
        elif shutil.which("wasm-tools"):
            result = subprocess.run(["wasm-tools", "validate", str(path)], capture_output=True, text=True)
            require(result.returncode == 0, f"wasm-tools rejeitou {path.name}: {result.stderr}")


def main():
    validators = {"elf": validate_elf, "pe": validate_pe, "macho": validate_macho, "wasm": validate_wasm}
    for name, (machine, kind) in FORMATS.items():
        data, path = load_artifact(name)
        if kind == "wasm":
            validate_wasm(data)
        else:
            validators[kind](data, machine)
        external_check(path, kind)
        print(f"OK {name}: {len(data)} bytes")
    print("Validacao estrutural dos sete artefatos concluida.")


if __name__ == "__main__":
    try:
        main()
    except Exception as exc:
        print(f"FALHA: {exc}", file=sys.stderr)
        raise SystemExit(1)

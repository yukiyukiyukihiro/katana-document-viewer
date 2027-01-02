#!/usr/bin/env python3
"""Create deterministic, dependency-free KDV format fixtures."""
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
from xml.sax.saxutils import escape
import re
import sys

WRAP_TEXT = "Alpha Beta Gamma Delta Epsilon Zeta"


def write_pdf(path: Path) -> None:
    pages = [("PAGE ONE / KDV PDF", "0.10 0.35 0.85"), ("PAGE TWO / KDV PDF", "0.85 0.25 0.10")]
    objects = [b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [3 0 R 6 0 R] /Count 2 >>"]
    for index, (label, color) in enumerate(pages):
        page = 3 + index * 3
        stream = f"q {color} rg 0 0 612 792 re f Q BT /F1 24 Tf 72 680 Td ({label}) Tj ET".encode()
        objects += [
            f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 {page + 1} 0 R >> >> /Contents {page + 2} 0 R >>".encode(),
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
            b"<< /Length " + str(len(stream)).encode() + b" >>\nstream\n" + stream + b"\nendstream",
        ]
    output = bytearray(b"%PDF-1.4\n")
    offsets = [0]
    for number, body in enumerate(objects, 1):
        offsets.append(len(output))
        output += f"{number} 0 obj\n".encode() + body + b"\nendobj\n"
    start = len(output)
    output += f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n".encode()
    output += b"".join(f"{offset:010d} 00000 n \n".encode() for offset in offsets[1:])
    output += f"trailer\n<< /Size {len(objects) + 1} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n".encode()
    path.write_bytes(output)


def zip_xml(path: Path, files: dict[str, str]) -> None:
    with ZipFile(path, "w", ZIP_DEFLATED) as archive:
        for name, content in files.items():
            info = ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
            info.compress_type = ZIP_DEFLATED
            archive.writestr(info, content.encode())


def write_xlsx(path: Path, *, scrollable: bool = False, wrapping: bool = False) -> None:
    workbook = '<?xml version="1.0"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Alpha" sheetId="1" r:id="rId1"/><sheet name="Beta" sheetId="2" r:id="rId2"/></sheets></workbook>'
    rels = '<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet2.xml"/></Relationships>'
    def sheet(value: str) -> str:
        distant_cell = '<c r="Z2" t="inlineStr"><is><t>Scroll edge</t></is></c>' if scrollable else ''
        if wrapping:
            rows = (
                '<row r="1" ht="60" customHeight="1">'
                f'<c r="A1" s="1" t="inlineStr"><is><t>{WRAP_TEXT}</t></is></c>'
                f'<c r="B1" t="inlineStr"><is><t>{WRAP_TEXT}</t></is></c>'
                '</row>'
            )
        else:
            rows = (
                f'<row r="1"><c r="A1" t="inlineStr"><is><t>{value}</t></is></c></row>'
                f'<row r="2"><c r="B2" t="inlineStr"><is><t>{value}-B2</t></is></c>{distant_cell}</row>'
            )
        return (
            '<?xml version="1.0"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">'
            f'<sheetData>{rows}</sheetData></worksheet>'
        )
    content_types = '<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/worksheets/sheet2.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/><Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/></Types>'
    styles = '<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><fonts count="1"><font><sz val="11"/></font></fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/></cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>'
    if wrapping:
        wrapped_style = ('<xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0" applyAlignment="1">'
                         '<alignment wrapText="1"/></xf>')
        styles = styles.replace('<cellXfs count="1">', '<cellXfs count="2">')
        styles = styles.replace('</cellXfs>', f'{wrapped_style}</cellXfs>')
    core = '<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties"><dc:creator xmlns:dc="http://purl.org/dc/elements/1.1/">KDV fixture</dc:creator><cp:lastModifiedBy>KDV fixture</cp:lastModifiedBy></cp:coreProperties>'
    app = '<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"><Application>KDV fixture generator</Application><AppVersion>1.0</AppVersion></Properties>'
    zip_xml(path, {"[Content_Types].xml": content_types, "_rels/.rels": '<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>', "docProps/core.xml": core, "docProps/app.xml": app, "xl/workbook.xml": workbook, "xl/_rels/workbook.xml.rels": rels, "xl/styles.xml": styles, "xl/worksheets/sheet1.xml": sheet("KDV-ZED-ALPHA"), "xl/worksheets/sheet2.xml": sheet("KDV-ZED-BETA")})


def write_docx(path: Path) -> None:
    body = "<w:body><w:p><w:r><w:t>KDV-ZED DOCX fixture</w:t></w:r></w:p><w:p><w:r><w:t>Deterministic page content.</w:t></w:r></w:p><w:sectPr><w:pgSz w:w=\"12240\" w:h=\"15840\"/></w:sectPr></w:body>"
    document = f'<?xml version="1.0"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">{body}</w:document>'
    zip_xml(path, {"[Content_Types].xml": '<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>', "_rels/.rels": '<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>', "word/document.xml": document})


def write_pptx(path: Path) -> None:
    slide = '<p:sld xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:cSld><p:spTree><p:nvGrpSpPr/><p:grpSpPr/><p:sp><p:nvSpPr/><p:spPr/><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr lang="en-US"/><a:t>KDV-ZED PPTX fixture</a:t></a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>'
    presentation = '<?xml version="1.0"?><p:presentation xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><p:sldIdLst><p:sldId id="256" r:id="rId1"/></p:sldIdLst><p:sldSz cx="12192000" cy="6858000"/></p:presentation>'
    presentation_rels = '<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide" Target="slides/slide1.xml"/></Relationships>'
    zip_xml(path, {"[Content_Types].xml": '<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/ppt/presentation.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"/><Override PartName="/ppt/slides/slide1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slide+xml"/></Types>', "_rels/.rels": '<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="ppt/presentation.xml"/></Relationships>', "ppt/presentation.xml": presentation, "ppt/_rels/presentation.xml.rels": presentation_rels, "ppt/slides/slide1.xml": slide})


def verify_outputs(directory: Path) -> None:
    pdf = (directory / "kdv-zed-two-page.pdf").read_bytes().decode("latin1")
    assert pdf.startswith("%PDF-1.4")
    assert "/Kids [3 0 R 6 0 R]" in pdf and "/Count 2" in pdf
    for page in (3, 6):
        page_object = re.search(rf"{page} 0 obj\n(.*?)\nendobj", pdf, re.S).group(1)
        font = int(re.search(r"/F1 (\d+) 0 R", page_object).group(1))
        stream = int(re.search(r"/Contents (\d+) 0 R", page_object).group(1))
        assert f"{font} 0 obj\n<< /Type /Font" in pdf
        assert f"{stream} 0 obj\n<< /Length" in pdf and "stream\n" in pdf[pdf.index(f"{stream} 0 obj"):]
    with ZipFile(directory / "kdv-zed-two-sheet.xlsx") as archive:
        rels = archive.read("xl/_rels/workbook.xml.rels").decode()
        assert 'Target="worksheets/sheet1.xml"' in rels and 'Target="worksheets/sheet2.xml"' in rels
    with ZipFile(directory / "kdv-zed-document.docx") as archive:
        assert 'Target="word/document.xml"' in archive.read("_rels/.rels").decode()
    with ZipFile(directory / "kdv-zed-slide.pptx") as archive:
        assert 'Target="ppt/presentation.xml"' in archive.read("_rels/.rels").decode()
        assert 'Target="slides/slide1.xml"' in archive.read("ppt/_rels/presentation.xml.rels").decode()


def main(output: str) -> None:
    directory = Path(output)
    directory.mkdir(parents=True, exist_ok=True)
    write_pdf(directory / "kdv-zed-two-page.pdf")
    write_xlsx(directory / "kdv-zed-two-sheet.xlsx")
    write_xlsx(directory / "kdv-zed-scroll.xlsx", scrollable=True)
    write_xlsx(directory / "kdv-zed-wrap.xlsx", wrapping=True)
    write_docx(directory / "kdv-zed-document.docx")
    write_pptx(directory / "kdv-zed-slide.pptx")
    verify_outputs(directory)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("usage: fixtures.py OUTPUT_DIR")
    main(sys.argv[1])

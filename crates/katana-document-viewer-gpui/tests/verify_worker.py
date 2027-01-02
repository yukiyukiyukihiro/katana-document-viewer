#!/usr/bin/env python3
"""Check the installed worker binaries against four real document fixtures."""

import argparse
import asyncio
from contextlib import asynccontextmanager
import hashlib
import json
from pathlib import Path
import struct
import tempfile

import generate_fixtures


@asynccontextmanager
async def document(worker: Path, source: Path, office_workers: Path):
    process = await asyncio.create_subprocess_exec(
        str(worker), "--stdio-v1", str(source), str(office_workers),
        stdin=asyncio.subprocess.PIPE, stdout=asyncio.subprocess.PIPE,
    )
    try:
        async with asyncio.timeout(60):
            yield process
    finally:
        process.stdin.close()
        try:
            await asyncio.wait_for(process.wait(), timeout=8)
        except TimeoutError:
            process.kill()
            await process.wait()
            raise


async def receive(process, command=None):
    if command is not None:
        packet = json.dumps(command).encode("utf-8")
        process.stdin.write(struct.pack("<I", len(packet)) + packet)
        await process.stdin.drain()
    size, = struct.unpack("<I", await process.stdout.readexactly(4))
    assert 0 < size <= 16 * 1024 * 1024, size
    result = json.loads(await process.stdout.readexactly(size))
    if result["status"] != "frame":
        return result["result"], None
    frame = result["result"]
    surface = frame["surface"]
    if surface["kind"] == "page":
        length = surface["width"] * surface["height"] * 4
        assert 0 < length <= 64 * 1024 * 1024, length
        return frame, await process.stdout.readexactly(length)
    return frame, None


async def check_pdf(worker, source, office_workers):
    async with document(worker, source, office_workers) as process:
        frame, blue = await receive(process)
        assert (frame["index"], frame["count"]) == (0, 2), frame
        frame, red = await receive(process, {"action": "next"})
        assert frame["index"] == 1, frame
        assert blue[2] > blue[0] and red[0] > red[2], (blue[:4], red[:4])
        frame, repeated = await receive(process, {"action": "previous"})
        assert frame["index"] == 0 and repeated == blue, frame
    assert process.returncode == 0, process.returncode


async def check_office(worker, source, office_workers):
    async with document(worker, source, office_workers) as process:
        frame, pixels = await receive(process)
        assert (frame["index"], frame["count"]) == (0, 1), frame
        box = frame["surface"]
        assert box["width"] > 100 and box["height"] > 100, box
        assert pixels[:4] == b"\xff\xff\xff\xff", pixels[:4]
        assert any(pixels[offset] < 96 for offset in range(0, len(pixels), 4))
    assert process.returncode == 0, process.returncode


def cell(frame, row, column):
    return next(item for item in frame["surface"]["cells"] if (item["row"], item["column"]) == (row, column))


async def check_spreadsheet(worker, source, office_workers):
    async with document(worker, source, office_workers) as process:
        frame, _ = await receive(process)
        assert frame["label"] == "Alpha", frame
        assert cell(frame, 0, 0)["text"] == "KDV-ZED-ALPHA"
        frame, _ = await receive(process, {"action": "next"})
        assert frame["label"] == "Beta", frame
        assert cell(frame, 0, 0)["text"] == "KDV-ZED-BETA"
        await check_resize_preserves_sheet_state(process)
        frame, _ = await receive(process, {"action": "previous"})
        assert frame["label"] == "Alpha" and cell(frame, 0, 0)["text"] == "KDV-ZED-ALPHA", frame
        await check_partial_cell(process)
    assert process.returncode == 0, process.returncode


async def check_resize_preserves_sheet_state(process):
    await receive(process, {"action": "resize", "width": 128, "height": 42})
    selected, _ = await receive(process, {"action": "select", "row": 1, "column": 1})
    selected_cell = cell(selected, 1, 1)
    assert selected_cell["text"] == "KDV-ZED-BETA-B2" and selected_cell["active"], selected_cell
    scrolled, _ = await receive(process, {"action": "scroll", "x": 13, "y": 5})
    assert_sheet_position(scrolled, (13, 5), (-13, -5), (77, 20))
    expanded, _ = await receive(process, {"action": "resize", "width": 151, "height": 43})
    assert_sheet_position(expanded, (13, 5), (-13, -5), (77, 20))
    fitted, _ = await receive(process, {"action": "resize", "width": 180, "height": 50})
    assert_sheet_position(fitted, (0, 0), (0, 0), (90, 25))


def assert_sheet_position(frame, scroll, first_bounds, selected_bounds):
    surface = frame["surface"]
    assert (surface["scroll_x"], surface["scroll_y"]) == scroll, surface
    first = cell(frame, 0, 0)
    assert (first["bounds"]["x"], first["bounds"]["y"]) == first_bounds, first
    selected = cell(frame, 1, 1)
    assert selected["text"] == "KDV-ZED-BETA-B2" and selected["active"], selected
    assert (selected["bounds"]["x"], selected["bounds"]["y"]) == selected_bounds, selected


async def check_partial_cell(process):
    resized, _ = await receive(process, {"action": "resize", "width": 128, "height": 42})
    assert cell(resized, 0, 0)["bounds"] == {"x": 0, "y": 0, "width": 90, "height": 25}
    scrolled, _ = await receive(process, {"action": "scroll", "x": 13, "y": 5})
    surface = scrolled["surface"]
    assert (surface["scroll_x"], surface["scroll_y"]) == (13, 5)
    left = cell(scrolled, 0, 0)
    assert left["bounds"] == {"x": -13, "y": -5, "width": 90, "height": 25}, left
    assert left["clipped_bounds"] == {"x": 0, "y": 0, "width": 77, "height": 20}, left
    right = cell(scrolled, 0, 1)
    assert right["bounds"] == {"x": 77, "y": -5, "width": 90, "height": 25}, right
    assert right["clipped_bounds"] == {"x": 77, "y": 0, "width": 51, "height": 20}, right


async def check_wrapping(worker, source, office_workers):
    async with document(worker, source, office_workers) as process:
        frame, _ = await receive(process)
        wrapped = cell(frame, 0, 0)
        plain = cell(frame, 0, 1)
        assert wrapped["text"] == plain["text"] == generate_fixtures.WRAP_TEXT
        assert wrapped["wrap_text"] and not plain["wrap_text"], (wrapped, plain)
        assert wrapped["bounds"]["width"] == plain["bounds"]["width"]
        assert wrapped["bounds"]["height"] == plain["bounds"]["height"] >= 80
    assert process.returncode == 0, process.returncode


async def check_failure(worker, source, office_workers, expected):
    async with document(worker, source, office_workers) as process:
        message, pixels = await receive(process)
        assert isinstance(message, str) and expected in message.lower() and pixels is None, message
    assert process.returncode == 0, process.returncode


async def verify(worker, office_workers):
    with tempfile.TemporaryDirectory(prefix="kdv-preview-fixtures-") as directory:
        generate_fixtures.main(directory)
        path = Path(directory)
        originals = {source: hashlib.sha256(source.read_bytes()).digest() for source in path.iterdir()}
        await check_pdf(worker, path / "kdv-zed-two-page.pdf", office_workers)
        docx = path / "kdv-zed-document.docx"
        await check_office(worker, docx, office_workers)
        await check_office(worker, path / "kdv-zed-slide.pptx", office_workers)
        await check_spreadsheet(worker, path / "kdv-zed-two-sheet.xlsx", office_workers)
        await check_wrapping(worker, path / "kdv-zed-wrap.xlsx", office_workers)
        broken = path / "invalid.pdf"
        broken.write_bytes(b"invalid PDF")
        await check_failure(worker, broken, office_workers, "pdf")
        await check_failure(worker, docx, path / "missing-workers", "unavailable")
        async with document(worker, docx, office_workers) as cancelled:
            cancelled.stdin.close()
        assert cancelled.returncode == 0, cancelled.returncode
        for source, checksum in originals.items():
            assert hashlib.sha256(source.read_bytes()).digest() == checksum, source
        print("PDF page restoration, DOCX/PPTX pixels, XLSX selection, clipping and wrapping, failures, worker exit and read-only input passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("worker", type=Path)
    parser.add_argument("office_workers", type=Path)
    args = parser.parse_args()
    asyncio.run(verify(args.worker.resolve(strict=True), args.office_workers.resolve(strict=True)))

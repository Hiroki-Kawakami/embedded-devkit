# What is said on a terminal, and elsewhere. Run with `PYTHONPATH=tools python3
# tools/devkit_cli/tests/test_terminal.py`.
import contextlib
import io
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from devkit_cli import process, summary, terminal
from devkit_cli.error import Error

SAY = "import sys; print('to stdout'); print('to stderr', file=sys.stderr); sys.exit({})"


class Terminal(io.StringIO):
    def isatty(self):
        return True

    def fileno(self):
        raise OSError


class Said(unittest.TestCase):
    def setUp(self):
        self.enterContext(mock.patch.dict(os.environ, {"TERM": "xterm"}))
        os.environ.pop("NO_COLOR", None)

    def streams(self, stream):
        out, err = stream(), stream()
        self.enterContext(contextlib.redirect_stdout(out))
        self.enterContext(contextlib.redirect_stderr(err))
        return out, err

    def test_styles_are_for_terminals(self):
        out, _ = self.streams(io.StringIO)
        terminal.say("Built", terminal.style("ui", "bold"), "green", stream=terminal.out)
        self.assertEqual(out.getvalue(), "  Built ui\n")
        out, _ = self.streams(Terminal)
        terminal.say("Built", "ui", "green", stream=terminal.out)
        self.assertEqual(out.getvalue(), "  \x1b[1;32mBuilt\x1b[0m ui\n")

    def test_no_color_leaves_the_progress(self):
        os.environ["NO_COLOR"] = "1"
        _, err = self.streams(Terminal)
        with terminal.Progress("Building", "ui", 4):
            pass
        self.assertIn("  Building ui  ────", err.getvalue())
        self.assertNotRegex(err.getvalue(), r"\x1b\[[0-9;]*m")

    def test_no_progress_elsewhere(self):
        for environment, stream in [({}, io.StringIO), ({"TERM": "dumb"}, Terminal)]:
            _, err = self.streams(stream)
            with mock.patch.dict(os.environ, environment), terminal.Progress("Building", "ui", 4) as progress:
                with progress.step("base"):
                    pass
            self.assertEqual(err.getvalue(), "")

    def test_lines_go_above_the_progress(self):
        _, err = self.streams(Terminal)
        with terminal.Progress("Building", "ui", 4):
            terminal.err.write("a warning")
        self.assertIn("\r\x1b[Ka warning\n\r", err.getvalue())
        self.assertTrue(err.getvalue().endswith("\r\x1b[K"))

    def test_the_progress_fits_the_line(self):
        progress = terminal.Progress("Building", "ui (tab5, release)", 25)
        with progress.step("devkit_ui"), progress.step("soc_esp32p4"), progress.step("devkit_ui"):
            for width in range(120):
                self.assertLessEqual(len(terminal.plain(progress.line(width))), width)
            self.assertIn("devkit_ui, soc_esp32p4", terminal.plain(progress.line(119)))
            self.assertTrue(terminal.plain(progress.line(70)).endswith("…"))
        self.assertEqual(progress.done, 3)

    def run_tool(self, code, **options):
        process.run([sys.executable, "-c", SAY.format(code)], **options)

    def test_a_tool_is_heard_if_it_fails(self):
        for stream in (io.StringIO, Terminal):
            out, err = self.streams(stream)
            self.run_tool(0)
            self.assertEqual((out.getvalue(), err.getvalue()), ("", ""))
            with self.assertRaises(Error):
                self.run_tool(3)
            self.assertEqual(sorted(err.getvalue().split("\n")), ["", "to stderr", "to stdout"])

    def test_a_tool_has_the_terminal(self):
        for stream, options, verbose, own in [(Terminal, {"shows_progress": True}, False, True),
                                              (io.StringIO, {"shows_progress": True}, False, False),
                                              (io.StringIO, {}, True, True), (Terminal, {}, False, False)]:
            self.streams(stream)
            with mock.patch.object(terminal, "verbose", verbose), mock.patch("subprocess.run") as run:
                run.return_value.returncode = 0
                process.run(["tool"], **options)
            self.assertEqual("stdout" not in run.call_args.kwargs, own)

    def pause(self, code, inside=lambda: None):
        """What a tool did that waits for a line in between, and what was said."""
        _, err = self.streams(io.StringIO)
        file = Path(self.enterContext(tempfile.TemporaryDirectory())) / "done"
        code = f"import sys\ndone = open({str(file)!r}, 'w', buffering=1)\nprint('begin')\n{code}"
        try:
            with process.paused([sys.executable, "-u", "-c", code], "MARK"):
                inside()
            error = None
        except Exception as e:
            error = str(e)
        return file.read_text(), err.getvalue(), error

    def test_a_listener_hears_all(self):
        self.streams(io.StringIO)
        listener = mock.Mock()
        terminal.listen(listener)
        self.addCleanup(terminal.listen, None)
        terminal.say("Built", "ui", "green")
        with terminal.Progress("Making", "all") as progress, progress.step("one"):
            pass
        self.assertEqual([call[0] for call in listener.method_calls], ["say", "progress"])
        self.assertIn("Built", listener.say.call_args[0][0])
        self.assertEqual(listener.progress.call_args[0][2], "one")

    def test_a_screen_shows_what_is_drawn(self):
        for drawn, lines in [("a\r\nb\r\n", ["a", "b", ""]), ("10%\r20%\r", ["20%"]), ("10%\r\x1b[2K5%", ["5%"]),
                             ("a\r\nb\r\n\x1b[1A\x1b[2K\x1b[1A\x1b[2Kc\r\n", ["c", "", ""]),
                             ("\x1b[?25l\x1b[31mred\x1b[0m", ["\x1b[31mred\x1b[0m"])]:
            for step in (1, len(drawn)):
                screen = terminal.Screen()
                for i in range(0, len(drawn), step):
                    screen.feed(drawn[i:i + step])
                self.assertEqual(screen.lines, lines)
        self.assertEqual(terminal.cut("ab\x1b[31mcd\x1b[0m", 3), "ab\x1b[31mc\x1b[0m")

    def test_a_tool_is_drawn_below_the_progress(self):
        draw = "import sys, time; print(sys.stdout.isatty()); print('10%', end='\\r'); print('20%'); " \
               "time.sleep(0.3); sys.exit({})"
        terminal.listen(mock.Mock())
        self.addCleanup(terminal.listen, None)
        for code in (0, 3):
            _, err = self.streams(Terminal)
            with self.assertRaises(Error) if code else contextlib.nullcontext():
                with terminal.task("Writing", "Wrote", "the flash", shows_progress=True):
                    process.run([sys.executable, "-c", draw.format(code)], shows_progress=True)
            self.assertIn("\n    True\x1b[0m\x1b[K\n    20%\x1b[0m\x1b[K\x1b[J\x1b[2A", err.getvalue())
            self.assertEqual("True\n20%\n" in err.getvalue(), code != 0)

    def test_a_tool_that_waits(self):
        wait = "print('MARK')\ndone.write('went on' if sys.stdin.readline() else 'given up')\n"
        self.assertEqual(self.pause(wait), ("went on", "", None))
        self.assertEqual(self.pause(wait, lambda: 1 / 0), ("given up", "", "division by zero"))
        name = Path(sys.executable).name
        done, said, error = self.pause(wait + "print('bad')\nsys.exit(2)")
        self.assertEqual((done, said.split(), error), ("went on", ["begin", "MARK", "bad"], f"{name} failed (2)"))
        self.assertEqual(self.pause("sys.exit(2)"), ("", "begin\n", f"{name} failed (2)"))
        self.assertEqual(self.pause(""), ("", "", f"{name} ended too early"))

    def test_a_task(self):
        _, err = self.streams(io.StringIO)
        with terminal.task("Writing", "Wrote", "the flash"):
            pass
        self.assertRegex(err.getvalue(), r"^  Writing the flash\n  Wrote the flash in \d\.\ds\n$")
        _, err = self.streams(io.StringIO)
        with self.assertRaises(Error), terminal.task("Writing", "Wrote", "the flash"):
            raise Error("no")
        self.assertEqual(err.getvalue(), "  Writing the flash\n")


class Summary(unittest.TestCase):
    ROWS = [("flash", "app", 1_074_512, 2 << 20, ""), ("flash", "bootloader", 15_000, 15_500, ""),
            ("ram", "static", 1, 1 << 20, ", 1,023 KB left for heap")]

    def test_the_table(self):
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual([terminal.plain(line) for line in summary.table(self.ROWS)], [
                "    flash  app          51%  1,050 / 2,048 KB",
                "           bootloader   97%     15 /    16 KB",
                "    ram    static        0%      1 / 1,024 KB, 1,023 KB left for heap"])

    def test_what_is_nearly_full_is_marked(self):
        with mock.patch.dict(os.environ, {"TERM": "xterm"}), contextlib.redirect_stdout(Terminal()):
            app, bootloader, _ = summary.table(self.ROWS)
        self.assertIn("\x1b[32m━", app)
        self.assertIn("\x1b[31m━", bootloader)


if __name__ == "__main__":
    unittest.main()

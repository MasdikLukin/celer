"""Compare native instruction bytes for the same algorithms on macOS."""
from pathlib import Path
from subprocess import check_output
from sys import argv
from tempfile import TemporaryDirectory

baseline, current = (Path(p).resolve() for p in argv[1:])
cases = [
    ('repeat', 'var total = 0\nfor i in range(1000000):\n    total += i\nprint(total)',
               'total := 0\nrepeat 1000000 as i:\n    total += i\nprint(total)'),
    ('append', 'var a: list[int] = []\nfor i in range(100000):\n    a.append(i)\nprint(len(a))',
               'var a: list[int] = []\nrepeat 100000 as i:\n    a.append(i)\nprint(len(a))'),
    ('swap', 'var x = 3\nvar y = 9\nfor i in range(100001):\n    let old = x\n    x = y\n    y = old\nprint(x,y)',
             'x,y := 3,9\nrepeat 100001:\n    x,y = y,x\nprint(x,y)'),
    ('tests', 'func main():\n    print(123)', 'func main():\n    print(123)\ntest "unused":\n    assert false'),
]
with TemporaryDirectory() as tmp:
    for label, old, new in cases:
        results, code = [], []
        for cli, program in [(baseline,old),(current,new)]:
            src = Path(tmp)/'main.cel'
            src.write_text(program+'\n')
            check_output([cli,'build',src],cwd=tmp)
            exe=Path(tmp)/'build/main'
            results.append(check_output([exe]))
            code.append(check_output(['otool','-t',exe]).splitlines()[2:])
        assert results[0]==results[1] and all(code)
        print(label, results[0].decode().strip(), 'same __text' if code[0]==code[1] else 'different __text')

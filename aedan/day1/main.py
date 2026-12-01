import sys
from pathlib import Path

ID_NUM: int = 3


def main() -> None:
    data = Path(sys.argv[1]).read_text().splitlines()
    freq = {x: data.count(x) for x in data}

    top = sorted(freq.items(), key=lambda x: x[1], reverse=True)

    top_total = 1
    bottom_total = 1
    for val in top[:ID_NUM]:
        top_total *= int(val[0])
    for val in top[(-1 * ID_NUM) :]:
        bottom_total *= int(val[0])
    print(top_total, bottom_total)


if __name__ == "__main__":
    main()

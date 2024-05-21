def input_num():
    return int(input())


def output_num(num):
    print(num)


def main():
    i = input_num()
    x = 0
    while x < 10:
        if x == 2:
            output_num(x)
        x += 1
        i -= 1
    output_num(i)


if __name__ == "__main__":
    main()

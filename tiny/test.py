def input_num():
    # This function should return the input number
    return int(input("Enter a number: "))


def output_num(num):
    # This function should handle the output
    print(num)


def main():
    fa = 0
    fb = 1
    t = fa + fb
    n = input_num()
    t = n - 1
    while n > 0:
        t = fb
        fb = fa + fb
        fa = t
        n -= 1
    output_num(fa)
    output_num(t)
    output_num(fb)


if __name__ == "__main__":
    main()

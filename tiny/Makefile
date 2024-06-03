test: test.o
	ld -o test test.o -lSystem -syslibroot `xcrun -sdk macosx --show-sdk-path` -e bb1 -arch arm64

test.o: test.s
	as -arch arm64 -o test.o test.s

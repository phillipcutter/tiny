out: out.o
	ld -o out out.o -lSystem -syslibroot `xcrun -sdk macosx --show-sdk-path` -e bb1 -arch arm64

out.o: out.s
	as -arch arm64 -o out.o out.s

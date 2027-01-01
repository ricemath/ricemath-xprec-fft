step "Exact numbers: no rounded decimal text in the files of tools/exact_scope.txt"
python3 -I tools/check_exact_numbers.py --self-test
python3 -I tools/check_exact_numbers.py

from invoice import total

if total(100, 7) != 107 or total(0, 7) != 0:
    raise SystemExit("invoicecheck requires integer cents")
print("balanced")

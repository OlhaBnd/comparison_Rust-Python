import heapq
import random
import time
import tracemalloc

tracemalloc.start()
start = time.time()

nums = [random.randint(0, 100) for _ in range(1000)]
top10 = heapq.nlargest(10, nums)

end = time.time()
current, peak = tracemalloc.get_traced_memory()

print("Top 10 numbers:", top10)
print("Time taken:", end - start, "seconds")
print(f"Memory used: current={current} bytes, peak={peak} bytes")

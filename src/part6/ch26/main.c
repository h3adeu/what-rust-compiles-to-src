#include <stdio.h>
#include <stdint.h>

typedef struct { int32_t x; int32_t y; } Point;

int  rust_add(int a, int b);
Point rust_move_point(Point p, int32_t dx, int32_t dy);
int32_t rust_sum(const int32_t *data, size_t len);

int main(void) {
    printf("rust_add(3, 4)        = %d\n", rust_add(3, 4));
    Point p = { 10, 20 };
    Point q = rust_move_point(p, 5, -5);
    printf("rust_move_point       = (%d, %d)\n", q.x, q.y);
    int32_t arr[] = {1, 2, 3, 4, 5};
    printf("rust_sum([1..5])      = %d\n", rust_sum(arr, 5));
    return 0;
}

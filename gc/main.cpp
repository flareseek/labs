#include <cstddef>
#include <iostream>
#include <unordered_set>
#include <vector>

struct gc_alloc_t {
    void* ptr; // 실제 할당된 힙 메모리 주소
    size_t size; // 할당 크기
    size_t alignment; // 정렬 크기
    bool marked; // 이번 GC 사이클에서 도달 가능 여부
};

struct gc_heap_t {
    std::vector<gc_alloc_t> allocs; // GC가 관리하는 모든 할당 목록
    std::unordered_set<void*> roots; // 탐색 시작점이 되는 루트 포인터 집합
};

void* gc_alloc(gc_heap_t& heap, size_t size, size_t alignment) {
    void* ptr = ::operator new(size, std::align_val_t(alignment));
    if (!ptr) return nullptr;

    std::memset(ptr, 0, size);

    heap.allocs.push_back(gc_alloc_t {
        .ptr = ptr,
        .size = size,
        .alignment = alignment,
        .marked = false
    });
    return ptr;
}

void gc_root(gc_heap_t& heap, void* ptr) {
    heap.roots.insert(ptr);
}

void gc_unroot(gc_heap_t& heap, void* ptr) {
    heap.roots.erase(ptr);
}

void gc_mark(gc_heap_t& heap, std::vector<gc_alloc_t*>& pending, void* ptr) {
    for (gc_alloc_t& alloc: heap.allocs) {
        if (alloc.marked) continue;

        if (alloc.ptr == ptr) {
            alloc.marked = true;
            pending.push_back(&alloc);
            return;
        }
    }
}

void gc_collect(gc_heap_t& heap) {
    std::vector<gc_alloc_t*> pending;

    for (gc_alloc_t& alloc: heap.allocs) alloc.marked = false;
    for (void* root: heap.roots) gc_mark(heap, pending, root);

    while (!pending.empty()) {
        gc_alloc_t* alloc = pending.back();
        pending.pop_back();

        std::byte* base = (std::byte*)(alloc->ptr);
        for (size_t offset = 0;
            offset + sizeof(void*) <= alloc->size;
            offset += sizeof(void*)) {
                void* ptr = nullptr;
                std::memcpy(&ptr, base + offset, sizeof(void*));
                gc_mark(heap, pending, ptr);
        }
    }

    std::erase_if(heap.allocs, [](gc_alloc_t alloc) {
        if (alloc.marked) {
            std::cout << "Keep: " << alloc.ptr << std::endl;
            return false;
        }
        std::cout << "Free: " << alloc.ptr << std::endl;
        ::operator delete(alloc.ptr, alloc.size, std::align_val_t(alloc.alignment));
        return true;
    });
}

struct node_t {
    uint32_t id;
    node_t* child;
};

int main() {
    gc_heap_t heap;
    node_t* node_a = (node_t*)gc_alloc(heap, sizeof(node_t), alignof(node_t));
    node_t* node_b = (node_t*)gc_alloc(heap, sizeof(node_t), alignof(node_t));

    node_a->id = 1;
    node_a->child = node_b;

    node_b->id = 2;
    node_b->child = nullptr;

    gc_root(heap, node_a);
    gc_collect(heap);

    gc_unroot(heap, node_a);
    gc_collect(heap);

    gc_collect(heap);

    return 0;
}

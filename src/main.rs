// A generic singly linked list for the game server. In the server it will
// hold things that join and leave in order: connected players, entities in
// a zone, queued events, etc.

/// A single node: owns its element and (optionally) the next node.
struct Node<T> {
    element: T,
    next: Option<Box<Node<T>>>,
}

/// The linked list itself. Owns the whole chain through `head`.
pub struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
    len: usize,
}

impl<T> LinkedList<T> {
    /// Creates an empty list.
    pub fn new() -> Self {
        LinkedList { head: None, len: 0 }
    }

    /// Adds an element to the END of the list (preserves join order).
    pub fn add(&mut self, element: T) {
        let new_node = Box::new(Node { element, next: None });

        // Walk a mutable cursor to the empty `next` slot at the tail.
        let mut cursor = &mut self.head;
        while cursor.is_some() {
            cursor = &mut cursor.as_mut().unwrap().next;
        }
        *cursor = Some(new_node);
        self.len += 1;
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Borrowing iterator so we can read the list without consuming it.
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head.as_deref(),
        }
    }
}

pub struct Iter<'a, T> {
    next: Option<&'a Node<T>>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        self.next.map(|node| {
            self.next = node.next.as_deref();
            &node.element
        })
    }
}

/// Frees every node when the list goes out of scope.
///
/// We unlink nodes one at a time in a loop. Each node is dropped (along
/// with its element) at the end of its iteration, and its `next` has
/// already been taken, so no node ever triggers a deep chain of nested
/// drops. The compiler-generated drop for `Option<Box<Node<T>>>` would
/// recurse once per node and could overflow the stack on a long list.
impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        let mut current = self.head.take();
        while let Some(mut node) = current {
            current = node.next.take();
            // `node` is dropped here: its element is dropped and its
            // heap allocation is freed.
        }
    }
}

// ---------------------------------------------------------------------
// Demo with a game-server type. Its Drop prints, so you can SEE every
// element being freed when the list goes out of scope.
// ---------------------------------------------------------------------

struct GameEntity {
    id: u32,
    name: String,
}

impl Drop for GameEntity {
    fn drop(&mut self) {
        println!("  dropping entity #{} ({})", self.id, self.name);
    }
}

fn main() {
    println!("--- Entities in a zone ---");
    {
        let mut zone: LinkedList<GameEntity> = LinkedList::new();
        println!("new list empty? {}", zone.is_empty());

        zone.add(GameEntity { id: 1, name: String::from("alice") });
        zone.add(GameEntity { id: 2, name: String::from("bob") });
        zone.add(GameEntity { id: 3, name: String::from("goblin") });

        println!("list length: {}", zone.len());
        for entity in zone.iter() {
            println!("  entity #{}: {}", entity.id, entity.name);
        }

        println!("leaving scope, list will be dropped...");
    } // `zone` dropped here: every node and entity is freed in order.
    println!("scope ended\n");

    println!("--- Large list (no stack overflow) ---");
    {
        let mut ticks: LinkedList<u32> = LinkedList::new();
        // Kept modest because add() walks to the tail (O(n) per call).
        for i in 0..20_000 {
            ticks.add(i);
        }
        println!("built list of {} elements", ticks.len());
    } // dropped iteratively, so no deep recursion
    println!("large list dropped cleanly");
}

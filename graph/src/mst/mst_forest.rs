// Minimum Spanning Tree | Forests
// The Umbristan Department of Forestry (UDF) is tackling a rather difficult problem, and the Umbristan
// government has assigned you as one of its best workers to go resolve the issue. When you arrive, you are
// quickly briefed on the problem at hand. Inside the Umbristan National Park there exists an area that has
// been closed off as fencing needs to be erected in the area. Your job is to split the area into different
// regions by connecting fences to the trees. The department has set up some rules for the fences.

// The department has counted the number of trees in the area as well as determined all possible
// tree pairs where a fence can be built between the pair.

// The fences need to be set up such that every tree in the area is connected to a fence.

// The fences should be connected to one another unless a connecting fence is unable to be built
// (You should be able to visit all the trees by walking along the fence, except when it's impossible using the list provided by the department).

// The department is on a very strict operating budget, so you need to minimize the metres of fencing required.

// Can you help them figure out the smallest amount of fencing required?

// It is possible that not all the nodes will be connected to one another depending on the tree pairs.
// Input will consist of trees the number of trees in the area labelled from 1 to n as well as pairs,
// a list consisting of the tuple [a, b, d] which denotes that a fence can be built between the trees a and b that will be d metres in length.

// Constraints
// 1 <= trees <= 10^5

// Examples
// Example 1:
// Input: trees = 5, pairs = [[1, 2, 1], [2, 4, 2], [3, 5, 3], [4, 4, 4]]
// Output: 6
// Explanation:
// We can erect fencing between trees for the following pairs, 1 and 2, 2 and 4, 3 and 5. With this every tree is connected by a fence and we have used 6 metres of fencing.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

// # Prim's algorithm
fn mst_forest(trees: i32, pairs: Vec<Vec<i32>>) -> i32 {
    let mut priority = BinaryHeap::<Reverse<(i32, i32)>>::new();
    let mut visited = vec![false; (trees + 1) as usize];
    let mut graph = vec![Vec::<(i32, i32)>::new(); (trees + 1) as usize];
    let mut total_fence_len = 0;

    for p in pairs {
        // a -> (weight, b), (weight, c) ...
        graph[p[0] as usize].push((p[2], p[1]));
        graph[p[1] as usize].push((p[2], p[0]));
    }

    // iteration over all trees ensures that disjoint parts are visited
    for start in 1..=trees {
        if visited[start as usize] {
            continue;
        }

        visited[start as usize] = true;

        for neighbors in graph[start as usize].iter() {
            // a -> (weight, b)
            priority.push(Reverse((neighbors.0, neighbors.1)));
        }

        while !priority.is_empty() {
            if let Some(c_node) = priority.pop() {
                let points_to_node = c_node.0.1;
                let len_to_node = c_node.0.0;
                if !visited[points_to_node as usize] {
                    visited[points_to_node as usize] = true;
                    total_fence_len += len_to_node;
                    for neighbors in graph[points_to_node as usize].iter() {
                        priority.push(Reverse((neighbors.0, neighbors.1)));
                    }
                }
            }
        }
    }

    total_fence_len
}

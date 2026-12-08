# What do I remember ?
1. Tree with cycles are graphs =) ; Graph without cycles are trees!!!
2. BFS / DFS should work but visited nodes must be accounted for.
3. Dijkstra for shortest path; A+ even better for shortest path.
4. Applicable in networks. 
5. Could be (un-)directed and or (un-)weighted. and or (a)cyclic

# 
Edges - connections
Vertex - node

DAG - directed acyclic graph
 - prerequisites
 - build system
 - task scheduling 

# how do you encode graps
Are these two vertices connected ?
with 2d array (Adjacency Matrix)
1 are connected or weight  
0 not connected 
i .... j
. 1
. 0 
.
j

time  O(1) look up
space O(Vertex^2) space


Who are these vertices neighbours ?
More common:
Adjacency list
store all neighbours in vector/array?

time O(Edges) - iterate over list to find yes/no
space O(Edges) - store only what you need

TRAVERCE -> and track what you are interested in ( changes )

Keep visited set so skip what you have seen.
BFS - queue 
DFS - stack or recursion

Graph is implicit not in memory
ask
1. What is vertex here ?
2. How are they connected ?


| What is the problem asking for?                               | Probable Solution you can go for |
| --- | --- |
| Can you reach a node, group exists or not, path exists or not | BFS or DFS |
| Fewest steps with unweighted graph                            | BFS |
| Cheapest cost with **non-negative weights**                   | Dijkstra's Algorithm *(BFS with a priority queue)* |
| Valid order with dependencies, cycle detection                | Topological Sort *(BFS where you also count)* |
| Connect everything for the *lowest* total cost                | Minimum Spanning Tree *(Kruskal or Prim)* |
| When the graph *isn't* given explicitly                       | Write "get_neighbours" yourself |

# Dijkstra's algorithm.

It is used to determine shortest path in a weighted graph.It doesn't work if weights are negative. it similar to BFS but it uses priority queue. We initialize priority queue with a source node where its priority is zero, meaning zero is the highest priority and it will be only node in the queue. Also, we're gonna store array of distances that will record distance to the shortest distance to neighbor. Indexes into this distance array will be name of the node, basically an implementation detail. Source node in this array has a distance zero, all other nodes has distance infinity. Also we have a graph representation and we could query all the neighbors of current node. We iterate through Q until it's empty. We at the first step we pop current node from a Q. We find all the neighbors of this node. We calculate distance to this neighbor node by adding distance to current node plus weight of the edge that connects it from current node to this neighbor that we iterate over. If this distance is smaller as previously recorded, we update this distance in an array that keeps record of the distances and insert this node into into the queue. As we insert potentially duplicate notes after popping, we should check if distance recorded in priority queue is bigger distance recorded in distance array. If it indeed bigger, we can switch skip this note because we know that the shortest node was already shortest path to this node was already processed. This ensures that when we pop a node from a queue it always has a shortest distance. That's a basically invariant of Dijkstra's algorithm. If there is a shortest passed from a source to current node, we could return it after loop have finished. If not, we could return infinity or other agreed upon value. 

# Kruskal's Algorithm

Establishes MST in weighted undirected graph. This tree total sum of weights will be minimal possible as algorithm is greedy and will chose minimal possible weight at each step.

1. Sort all the edges in acceding order.
2. Get edge with minimal weight from sorted list and try 
to insert it into final MST. Final MST is formed with help of DSU (disjoint union set). Such set allows efficient answer if two nodes belong to the same set. (DSU could hold multiple disjointed sets). Check if nodes are in the same is done with help of
find operation (find(node_a) != find(node_b)). It returns id of the set (parent node as DSU uses trees and child point back to it parent. find takes child and return id of top parent.)
set_id=find(node_a)
and insertion is done
union(node_a, node_b)
3. Repeat step 2 until will have MST has total initial nodes - 1 edges, at this point
it is guarantee that we have MST. Or terminate if we don't have anymore edges to process - initial graph was disjointed. 


# Prim's algorithm

It works with weighted undirected graph and creates MST.

1. Chose arbitrary nodes from the input graph. This will be a starting node.
2. Add all its neighboring edges to priority queue. ( PQ sorts them in ascending order by weight (weight,u,v). )
3. Pop edge and if it points to not visited before node add this node to the MST and add edges of newly add node to PQ.
4. Iterate until PQ until it is empty or MST has node-1 edges.

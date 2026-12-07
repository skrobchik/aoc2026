use std::cmp::Ordering::{Less, Greater};
use std::collections::{BTreeMap, VecDeque};
use glam::{IVec2};
use itertools::Itertools;

fn distance_to(nodes: &[u32], neighbors: &BTreeMap<u32, Vec<u32>>) -> BTreeMap<u32, u32> {
    let mut distance: BTreeMap<u32, u32> = BTreeMap::new();
    let mut frontier: VecDeque<(u32, u32)> = nodes.iter().map(|node| (*node, 0)).collect();
    while let Some((node, d)) = frontier.pop_front() {
        if distance.contains_key(&node) {
            continue;
        }
        distance.insert(node, d);
        for neighbor in &neighbors[&node] {
            frontier.push_back((*neighbor, d+1));
        }
    }
    distance
}

/// Coordinates relative to bottom-left corner
///
/// bottom left corner is (0,0)
/// top left corner is (0,h-1)
/// bottom left corner is (w-1, 0)
/// top right corner is (w-1,h-1)
fn compute_relative_coordinates(bottom_left: u32, top_left: u32, bottom_right: u32, top_right: u32, neighbors: &BTreeMap<u32, Vec<u32>>) -> Option<BTreeMap<u32, IVec2>> {
    let distance_to_bottom_left = distance_to(&[bottom_left], &neighbors);
    let distance_to_top_left = distance_to(&[top_left], &neighbors);
    let distance_to_bottom_right = distance_to(&[bottom_right], &neighbors);
    let distance_to_top_right = distance_to(&[top_right], &neighbors);

    let mut coordinates: BTreeMap<u32, IVec2> = BTreeMap::new();
    let mut stack: Vec<(u32, IVec2)> = vec![(bottom_left, (0, 0).into())];
    while let Some((node, coord)) = stack.pop() {
        if coordinates.contains_key(&node) {
            continue;
        }
        coordinates.insert(node, coord);
        for neighbor in &neighbors[&node] {
            let neighbor_coord = match (
                distance_to_bottom_left[&node].cmp(&distance_to_bottom_left[neighbor]),
                distance_to_top_left[&node].cmp(&distance_to_top_left[neighbor]),
                distance_to_bottom_right[&node].cmp(&distance_to_bottom_right[neighbor]),
                distance_to_top_right[&node].cmp(&distance_to_top_right[neighbor])
            ) {
                (Less, Greater, Less, Greater) => coord - IVec2::Y,
                (Greater, Less, Greater, Less) => coord + IVec2::Y,
                (Less, Less, Greater, Greater) => coord - IVec2::X,
                (Greater, Greater, Less, Less) => coord + IVec2::X,
                _ => return None,
            };
            stack.push((*neighbor, neighbor_coord));
        }
    }

    Some(coordinates)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = std::fs::read_to_string("day6.txt")?;
    let mut neighbors: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for line in input.trim().lines() {
        let (node, node_neighbors) = line.trim().split_once("-").ok_or("bad input")?;
        let node_neighbors: Vec<u32> = node_neighbors.trim().split(",").map(|s| s.trim().parse()).collect::<Result<Vec<_>, _>>()?;
        let node: u32 = node.trim().parse()?;
        for neighbor in node_neighbors {
            neighbors.entry(neighbor).or_default().push(node);
            neighbors.entry(node).or_default().push(neighbor);
        }
    }
    let neighbors = neighbors;

    let num_nodes = neighbors.len();
    let grid_size = num_nodes.isqrt();
    assert_eq!(grid_size*grid_size, num_nodes, "grid is a square");

    let corners: Vec<u32> = neighbors.iter().filter(|(_, neighbors)| neighbors.len() == 2).map(|(corner, _)| *corner).collect();
    let distance_to_corner: BTreeMap<u32, u32> = distance_to(&corners, &neighbors);
    dbg!(&corners);

    let center = distance_to_corner.iter().max_by_key(|(_, d)| *d).unwrap();
    println!("center: {}, distance to corner: {}", center.0, center.1);

    let p1 = IVec2::new(47, 30);
    let p2 = IVec2::new(29, 59);
    let p3 = IVec2::new(56, 35);
    let goal = 2026;
    // let p1 = IVec2::new(11, 20);
    // let p2 = IVec2::new(10, 22);
    // let p3 = IVec2::new(12, 20);
    // let goal = 7;

    let corner_solutions = corners.iter().permutations(4).filter(|corners| {
       let Some(relative_coordinates) = compute_relative_coordinates(*corners[0], *corners[1], *corners[2], *corners[3], &neighbors) else { return false; };
        relative_coordinates[&2] - relative_coordinates[&1] == p2 - p1 &&
        relative_coordinates[&3] - relative_coordinates[&1] == p3 - p1
    }).collect::<Vec<_>>();
    assert_eq!(corner_solutions.len(), 1);
    let corners = &corner_solutions[0];

    let relative_coordinates = compute_relative_coordinates(*corners[0], *corners[1], *corners[2], *corners[3], &neighbors).unwrap();
    let p_bottom_left = p1 - relative_coordinates[&1];
    let p_goal = p_bottom_left + relative_coordinates[&goal];

    println!("part 2: {}", p_goal);

    Ok(())
}

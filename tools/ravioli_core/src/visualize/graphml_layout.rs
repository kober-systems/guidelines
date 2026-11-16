use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Default, serde::Serialize)]
pub(super) struct Geometry {
  pub x: usize,
  pub y: usize,
  pub width: usize,
  pub height: usize,
}

// Compute SCCs with two depth-first passes; edges point from source to target.
fn visit(node: usize, edges: &[Vec<usize>], seen: &mut [bool], order: &mut Vec<usize>) {
  if seen[node] { return; }
  seen[node] = true;
  for &next in &edges[node] { visit(next, edges, seen, order); }
  order.push(node);
}

fn ranks(count: usize, pairs: &[(usize, usize)]) -> Vec<usize> {
  let mut edges = vec![vec![]; count];
  let mut reverse = vec![vec![]; count];
  for &(from, to) in pairs { edges[from].push(to); reverse[to].push(from); }
  let mut seen = vec![false; count];
  let mut order = vec![];
  for i in 0..count { visit(i, &edges, &mut seen, &mut order); }
  seen.fill(false);
  let mut component = vec![0; count];
  let mut count_components = 0;
  for &i in order.iter().rev() {
    if !seen[i] {
      let mut members = vec![];
      visit(i, &reverse, &mut seen, &mut members);
      for member in members { component[member] = count_components; }
      count_components += 1;
    }
  }
  let mut rank = vec![0; count_components];
  // Kosaraju discovers components in topological order.
  for c in 0..count_components {
    for &(from, to) in pairs {
      if component[from] == c && component[to] != c {
        rank[component[to]] = rank[component[to]].max(rank[c] + 1);
      }
    }
  }
  // Shift a component right when all of its outgoing targets are farther
  // than the next column. Components without outgoing edges stay put.
  let mut left_to_right: Vec<_> = (0..count_components).collect();
  left_to_right.sort_by_key(|&c| (rank[c], c));
  for c in left_to_right {
    let nearest = pairs.iter().filter_map(|&(from, to)| {
      (component[from] == c && component[to] != c).then_some(rank[component[to]])
    }).min();
    if let Some(nearest) = nearest {
      if nearest > rank[c] + 1 { rank[c] = nearest - 1; }
    }
  }
  component.into_iter().map(|c| rank[c]).collect()
}

fn prioritized_ranks(count: usize, pairs: &[(usize, usize, bool)]) -> Vec<usize> {
  let mut accepted: Vec<_> = pairs.iter().filter(|edge| edge.2).copied().collect();
  for &(from, to, priority) in pairs.iter().filter(|edge| !edge.2) {
    let mut stack = vec![(to, false)];
    let mut seen = BTreeSet::new();
    let mut conflicts = false;
    while let Some((node, high)) = stack.pop() {
      if !seen.insert((node, high)) { continue; }
      if node == from && high { conflicts = true; break; }
      for &(source, target, strong) in &accepted {
        if source == node { stack.push((target, high || strong)); }
      }
    }
    if !conflicts { accepted.push((from, to, priority)); }
  }
  ranks(count, &accepted.iter().map(|&(a, b, _)| (a, b)).collect::<Vec<_>>())
}

fn size_group(id: usize, children: &[Vec<usize>], constraints: &[Vec<(usize, usize, bool)>], geometry: &mut [Geometry]) {
  for &child in &children[id] { size_group(child, children, constraints, geometry); }
  if children[id].is_empty() {
    geometry[id] = Geometry { x: 0, y: 0, width: 60, height: 40 };
    return;
  }
  let members = &children[id];
  let indexes: BTreeMap<_, _> = members.iter().enumerate().map(|(i, &node)| (node, i)).collect();
  let pairs: Vec<_> = constraints[id].iter().map(|(a,b,high)| (indexes[a], indexes[b], *high)).collect();
  let ranks = prioritized_ranks(members.len(), &pairs);
  let mut widths = vec![0; ranks.iter().max().copied().unwrap_or(0) + 1];
  for (index, &child) in members.iter().enumerate() { widths[ranks[index]] = widths[ranks[index]].max(geometry[child].width); }
  let mut columns = vec![0; widths.len()];
  for i in 1..widths.len() { columns[i] = columns[i-1] + widths[i-1] + 80; }
  let padding = if id == 0 { 0 } else { 30 };
  let mut heights = vec![padding; widths.len()];
  for (index, &child) in members.iter().enumerate() {
    let rank = ranks[index];
    geometry[child].x = padding + columns[rank];
    geometry[child].y = heights[rank];
    heights[rank] += geometry[child].height + 40;
  }
  geometry[id].width = 2 * padding + columns.last().copied().unwrap_or(0) + widths.last().copied().unwrap_or(0);
  geometry[id].height = heights.into_iter().max().unwrap_or(0).saturating_sub(40) + padding;
}

fn translate(id: usize, children: &[Vec<usize>], geometry: &mut [Geometry]) {
  for &child in &children[id] {
    geometry[child].x += geometry[id].x;
    geometry[child].y += geometry[id].y;
    translate(child, children, geometry);
  }
}

#[cfg(test)]
fn calculate(parents: &[Option<usize>], dependencies: &[(usize, usize)]) -> Vec<Geometry> {
  calculate_prioritized(parents, &dependencies.iter().map(|&(a,b)| (a,b,true)).collect::<Vec<_>>())
}

pub(super) fn calculate_prioritized(parents: &[Option<usize>], dependencies: &[(usize, usize, bool)]) -> Vec<Geometry> {
  let mut children = vec![vec![]; parents.len()];
  for (id, parent) in parents.iter().enumerate().skip(1) {
    if let Some(parent) = parent { children[*parent].push(id); }
  }
  let mut constraints = vec![vec![]; parents.len()];
  for &(source, target, high) in dependencies {
    if source == target { continue; }
    let mut ancestors = BTreeSet::new();
    let mut current = Some(source);
    while let Some(id) = current { ancestors.insert(id); current = parents[id]; }
    let mut target_branch = target;
    while let Some(parent) = parents[target_branch] {
      if ancestors.contains(&parent) { break; }
      target_branch = parent;
    }
    let Some(common) = parents[target_branch] else { continue; };
    let mut source_branch = source;
    while parents[source_branch] != Some(common) {
      let Some(parent) = parents[source_branch] else { break; };
      source_branch = parent;
    }
    if source_branch != target_branch && parents[source_branch] == Some(common) {
      constraints[common].push((source_branch, target_branch, high));
    }
  }
  let mut geometry = vec![Geometry::default(); parents.len()];
  size_group(0, &children, &constraints, &mut geometry);
  translate(0, &children, &mut geometry);
  geometry
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn nodes_without_incoming_edges_start_in_the_leftmost_column() {
    let layout = calculate(&[None, Some(0), Some(0), Some(0)], &[(1, 2)]);
    assert_eq!(layout[1].x, layout[3].x);
    assert!(layout[1].x < layout[2].x);
  }

  #[test]
  fn nodes_with_only_distant_targets_move_next_to_their_nearest_target() {
    let layout = calculate(&[None, Some(0), Some(0), Some(0), Some(0), Some(0)], &[(1, 5), (2, 3), (3, 4), (4, 5)]);
    assert_eq!(layout[1].x, layout[4].x);
    assert!(layout[2].x < layout[1].x);
    assert!(layout[1].x < layout[5].x);
  }

  #[test]
  fn high_priority_connections_win_over_conflicting_low_priority_connections() {
    let result = prioritized_ranks(2, &[(0, 1, true), (1, 0, false)]);
    assert!(result[0] < result[1]);
    let cycle = prioritized_ranks(2, &[(0, 1, true), (1, 0, true)]);
    assert_eq!(cycle[0], cycle[1]);
    let low_cycle = prioritized_ranks(2, &[(0, 1, false), (1, 0, false)]);
    assert_eq!(low_cycle[0], low_cycle[1]);
  }

  #[test]
  fn users_are_left_of_dependencies_and_cycles_share_a_rank() {
    let layout = calculate(&[None, Some(0), Some(0), Some(0)], &[(1, 2), (2, 3), (3, 2)]);
    assert!(layout[1].x < layout[2].x);
    assert_eq!(layout[2].x, layout[3].x);
    assert_ne!(layout[2].y, layout[3].y);
  }

  #[test]
  fn nested_dependencies_order_groups_and_groups_contain_children() {
    let layout = calculate(&[None, Some(0), Some(0), Some(1), Some(2)], &[(3, 4)]);
    assert!(layout[1].x < layout[2].x);
    for (parent, child) in [(1, 3), (2, 4)] {
      assert!(layout[child].x >= layout[parent].x);
      assert!(layout[child].x + layout[child].width <= layout[parent].x + layout[parent].width);
      assert!(layout[child].y + layout[child].height <= layout[parent].y + layout[parent].height);
    }
  }
}

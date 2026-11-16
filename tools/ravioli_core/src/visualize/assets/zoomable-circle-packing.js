(() => {
  const graphData = document.getElementById("graph-data");
  if (!graphData) return;
  const data = JSON.parse(graphData.textContent);
  if (!data.nodes || !data.nodes.length) return;

  const nodes = data.nodes;
  const root = nodes[0];
  const children = new Set(nodes.slice(1).map((node) => node.parent));
  const chart = d3.select("#chart");
  const svg = chart.append("svg").attr("role", "img").attr("aria-label", "Zoomable code graph");
  const bounds = (node) => {
    const padding = 30;
    return [node.x - padding, node.y - padding, Math.max(node.width, 1) + padding * 2, Math.max(node.height, 1) + padding * 2].join(" ");
  };
  svg.attr("viewBox", bounds(root));
  const zoom = (event, node) => {
    event.stopPropagation();
    svg.transition().duration(event.altKey ? 7500 : 750).attr("viewBox", bounds(node));
  };
  svg.on("click", (event) => zoom(event, root));

  const groups = nodes.slice(1).filter((node) => children.has(nodes.indexOf(node)));
  const leaves = nodes.slice(1).filter((node) => !children.has(nodes.indexOf(node)));
  svg.append("g").selectAll("rect").data(groups).join("rect")
    .attr("class", "node").attr("x", (n) => n.x).attr("y", (n) => n.y)
    .attr("width", (n) => n.width).attr("height", (n) => n.height).attr("rx", 8)
    .attr("fill", "hsl(152 65% 35% / .22)").on("click", zoom);
  svg.append("g").selectAll("line").data(data.edges).join("line")
    .attr("class", (edge) => `connection ${(edge.problematic || []).length ? "problematic" : ""}`)
    .attr("x1", (edge) => nodes[edge.source].x + nodes[edge.source].width / 2)
    .attr("y1", (edge) => nodes[edge.source].y + nodes[edge.source].height / 2)
    .attr("x2", (edge) => nodes[edge.target].x + nodes[edge.target].width / 2)
    .attr("y2", (edge) => nodes[edge.target].y + nodes[edge.target].height / 2);
  svg.append("g").selectAll("ellipse").data(leaves).join("ellipse")
    .attr("class", "node").attr("cx", (n) => n.x + n.width / 2).attr("cy", (n) => n.y + n.height / 2)
    .attr("rx", (n) => n.width / 2).attr("ry", (n) => n.height / 2)
    .attr("fill", (n) => n.kind === "file" ? "hsl(274 65% 70%)" : "white");
  svg.append("g").selectAll("text").data(nodes.slice(1)).join("text")
    .attr("x", (n) => n.x + n.width / 2)
    .attr("y", (n) => children.has(nodes.indexOf(n)) ? n.y + 15 : n.y + n.height / 2 + 4)
    .text((n) => n.name);
})();

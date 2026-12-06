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
  svg.append("defs").append("marker").attr("id", "connection-arrow")
    .attr("viewBox", "0 -5 10 10").attr("refX", 9).attr("refY", 0)
    .attr("markerWidth", 7).attr("markerHeight", 7).attr("orient", "auto")
    .append("path").attr("d", "M0,-5L10,0L0,5Z").attr("fill", "context-stroke");
  const center = (node) => [node.x + node.width / 2, node.y + node.height / 2];
  const endPoint = (edge) => {
    const source = nodes[edge.source], target = nodes[edge.target];
    const [sx, sy] = center(source), [tx, ty] = center(target);
    const dx = tx - sx, dy = ty - sy;
    if (!dx && !dy) return [tx, ty];
    const rx = target.width / 2 || 1, ry = target.height / 2 || 1;
    const scale = children.has(edge.target)
      ? Math.min(dx ? rx / Math.abs(dx) : Infinity, dy ? ry / Math.abs(dy) : Infinity)
      : 1 / Math.sqrt((dx / rx) ** 2 + (dy / ry) ** 2);
    return [tx - dx * Math.min(scale, 1), ty - dy * Math.min(scale, 1)];
  };
  const bounds = (node) => {
    const padding = 30;
    return [node.x - padding, node.y - padding, Math.max(node.width, 1) + padding * 2, Math.max(node.height, 1) + padding * 2].join(" ");
  };
  svg.attr("viewBox", bounds(root));
  const zoom = (event, node) => {
    if (suppressClick) { suppressClick = false; event.stopPropagation(); return; }
    event.stopPropagation();
    svg.transition().duration(event.altKey ? 7500 : 750).attr("viewBox", bounds(node));
  };
  let gesture = null;
  let suppressClick = false;
  const element = svg.node();
  const currentView = () => {
    const view = element.viewBox.baseVal;
    return [view.x, view.y, view.width, view.height];
  };
  const point = (event, matrix) => new DOMPoint(event.clientX, event.clientY).matrixTransform(matrix);
  const selection = svg.append("rect").attr("class", "zoom-selection").style("display", "none");
  svg.on("click", (event) => {
    if (suppressClick) { suppressClick = false; event.stopPropagation(); return; }
    zoom(event, root);
  });
  svg.on("wheel.diagram", (event) => {
    event.preventDefault();
    svg.interrupt();
    const [x, y, width, height] = currentView();
    const anchor = point(event, element.getScreenCTM().inverse());
    const scale = Math.exp(Math.max(-2, Math.min(2, event.deltaY * 0.001)));
    svg.attr("viewBox", [anchor.x + (x - anchor.x) * scale, anchor.y + (y - anchor.y) * scale, width * scale, height * scale].join(" "));
  }, { passive: false });
  svg.on("pointerdown.diagram", (event) => {
    if (event.button !== 0 || (event.target !== element && !event.shiftKey)) return;
    suppressClick = false;
    svg.interrupt();
    const matrix = element.getScreenCTM().inverse();
    gesture = { start: point(event, matrix), matrix, view: currentView(), x: event.clientX, y: event.clientY, area: event.shiftKey, moved: false };
    element.setPointerCapture(event.pointerId);
  });
  svg.on("pointermove.diagram", (event) => {
    if (!gesture) return;
    if (Math.hypot(event.clientX - gesture.x, event.clientY - gesture.y) > 4) gesture.moved = true;
    if (!gesture.moved) return;
    const p = point(event, gesture.matrix), dx = p.x - gesture.start.x, dy = p.y - gesture.start.y;
    if (gesture.area) {
      selection.raise().style("display", null).attr("x", Math.min(p.x, gesture.start.x)).attr("y", Math.min(p.y, gesture.start.y))
        .attr("width", Math.abs(dx)).attr("height", Math.abs(dy));
    } else {
      const [x, y, width, height] = gesture.view;
      svg.attr("viewBox", [x - dx, y - dy, width, height].join(" "));
    }
  });
  const finishGesture = (event) => {
    if (!gesture) return;
    if (gesture.moved && gesture.area && event.type !== "pointercancel") {
      const p = point(event, gesture.matrix);
      const width = Math.abs(p.x - gesture.start.x), height = Math.abs(p.y - gesture.start.y);
      if (width > 0 && height > 0) svg.attr("viewBox", [Math.min(p.x, gesture.start.x), Math.min(p.y, gesture.start.y), width, height].join(" "));
    }
    suppressClick = gesture.moved;
    gesture = null;
    selection.style("display", "none");
    if (element.hasPointerCapture(event.pointerId)) element.releasePointerCapture(event.pointerId);
  };
  svg.on("pointerup.diagram pointercancel.diagram", finishGesture);

  const groups = nodes.slice(1).filter((node) => children.has(nodes.indexOf(node)));
  const leaves = nodes.slice(1).filter((node) => !children.has(nodes.indexOf(node)));
  const connectionCounts = nodes.map((_node, id) => data.edges.reduce((counts, edge) => ({
    incoming: counts.incoming + (edge.target === id ? 1 : 0),
    outgoing: counts.outgoing + (edge.source === id ? 1 : 0),
  }), { incoming: 0, outgoing: 0 }));
  const nodeTooltip = (node) => {
    const { incoming, outgoing } = connectionCounts[nodes.indexOf(node)];
    return `Name: ${node.name}\nKind: ${node.kind}\nIncoming connections: ${incoming}\nOutgoing connections: ${outgoing}`;
  };
  const groupNodes = svg.append("g").selectAll("rect").data(groups).join("rect")
    .attr("class", "node").attr("x", (n) => n.x).attr("y", (n) => n.y)
    .attr("width", (n) => n.width).attr("height", (n) => n.height).attr("rx", 8)
    .attr("fill", "hsl(152 65% 35% / .22)").on("click", zoom);
  const coordinates = (selection) => selection
    .attr("x1", (edge) => center(nodes[edge.source])[0])
    .attr("y1", (edge) => center(nodes[edge.source])[1])
    .attr("x2", (edge) => endPoint(edge)[0])
    .attr("y2", (edge) => endPoint(edge)[1]);
  const edges = svg.append("g").selectAll("line").data(data.edges).join("line")
    .attr("class", (edge) => `connection ${(edge.problematic || []).length ? "problematic" : ""}`)
    .attr("marker-end", "url(#connection-arrow)").call(coordinates);
  const leafNodes = svg.append("g").selectAll("ellipse").data(leaves).join("ellipse")
    .attr("class", "node").attr("cx", (n) => n.x + n.width / 2).attr("cy", (n) => n.y + n.height / 2)
    .attr("rx", (n) => n.width / 2).attr("ry", (n) => n.height / 2)
    .attr("fill", (n) => n.kind === "file" ? "hsl(274 65% 70%)" : "white");
  groupNodes.append("title").text(nodeTooltip);
  leafNodes.append("title").text(nodeTooltip);
  svg.append("g").selectAll("text").data(nodes.slice(1)).join("text")
    .attr("x", (n) => n.x + n.width / 2)
    .attr("y", (n) => children.has(nodes.indexOf(n)) ? n.y + 15 : n.y + n.height / 2 + 4)
    .text((n) => n.name);
  const label = svg.append("text").attr("class", "connection-label").style("display", "none");
  const hitLines = svg.append("g").selectAll("line").data(data.edges).join("line")
    .attr("class", "connection-hit").call(coordinates)
    .on("mouseenter", (_event, edge) => {
      edges.classed("connection-highlight", (item) => item === edge);
      svg.selectAll(".node").classed("node-highlight", (node) => node === nodes[edge.source] || node === nodes[edge.target]);
      const [sx, sy] = center(nodes[edge.source]), [tx, ty] = endPoint(edge);
      label.attr("x", (sx + tx) / 2).attr("y", (sy + ty) / 2 - 6)
        .text(edge.kind).style("display", null);
    })
    .on("mouseleave", () => {
      edges.classed("connection-highlight", false);
      svg.selectAll(".node").classed("node-highlight", false);
      label.style("display", "none");
    });
  hitLines.append("title").text((edge) => edge.kind);

  const enabledTypes = new Set(data.edges.map((edge) => edge.kind));
  const impactDepth = document.getElementById("impact-depth");
  const impactDirection = document.getElementById("impact-direction");
  for (let depth = 2; depth < nodes.length; depth++) {
    const option = document.createElement("option");
    option.value = String(depth);
    option.textContent = String(depth);
    impactDepth.append(option);
  }
  const childDepth = document.getElementById("child-depth");
  const childIds = nodes.map(() => []);
  nodes.forEach((node, id) => { if (node.parent !== null) childIds[node.parent].push(id); });
  let maxChildDepth = 0;
  for (let id = 1; id < nodes.length; id++) {
    let depth = 0, parent = nodes[id].parent;
    while (parent !== null) { depth++; parent = nodes[parent].parent; }
    maxChildDepth = Math.max(maxChildDepth, depth);
  }
  for (let depth = 1; depth <= maxChildDepth; depth++) {
    const option = document.createElement("option");
    option.value = String(depth);
    option.textContent = String(depth);
    childDepth.append(option);
  }
  let hoveredNode = null;
  const highlightImpact = () => {
    if (hoveredNode === null) return;
    const limit = impactDepth.value === "all" ? Infinity : Number(impactDepth.value);
    const childLimit = childDepth.value === "all" ? Infinity : Number(childDepth.value);
    const visited = new Set([hoveredNode]);
    const expanded = new Set();
    const highlightedEdges = new Set();
    let frontier = [hoveredNode];
    for (let depth = 0; depth < limit && frontier.length; depth++) {
      const sources = new Set();
      const queue = frontier.map((id) => [id, 0]);
      for (let i = 0; i < queue.length; i++) {
        const [id, childLevel] = queue[i];
        sources.add(id);
        visited.add(id);
        if (childLevel < childLimit) {
          for (const child of childIds[id]) queue.push([child, childLevel + 1]);
        }
      }
      const next = [];
      for (const edge of data.edges) {
        const from = impactDirection.value === "using" ? edge.source : edge.target;
        const to = impactDirection.value === "using" ? edge.target : edge.source;
        if (!enabledTypes.has(edge.kind) || !sources.has(from) || expanded.has(from)) continue;
        highlightedEdges.add(edge);
        visited.add(to);
        if (!expanded.has(to)) next.push(to);
      }
      for (const id of sources) expanded.add(id);
      frontier = [...new Set(next)];
    }
    edges.classed("connection-highlight", (edge) => highlightedEdges.has(edge));
    svg.selectAll(".node").classed("node-highlight", (node) => visited.has(nodes.indexOf(node)));
  };
  svg.selectAll(".node")
    .on("mouseenter", (_event, node) => { hoveredNode = nodes.indexOf(node); highlightImpact(); })
    .on("mouseleave", () => {
      hoveredNode = null;
      edges.classed("connection-highlight", false);
      svg.selectAll(".node").classed("node-highlight", false);
    });
  impactDepth.addEventListener("change", highlightImpact);
  impactDirection.addEventListener("change", highlightImpact);
  childDepth.addEventListener("change", highlightImpact);
  const filters = document.getElementById("connection-filters");
  const updateConnectionVisibility = () => {
    const display = (edge) => enabledTypes.has(edge.kind) ? null : "none";
    edges.style("display", display).classed("connection-highlight", false);
    hitLines.style("display", display);
    svg.selectAll(".node").classed("node-highlight", false);
    label.style("display", "none");
    highlightImpact();
  };
  for (const kind of [...enabledTypes].sort()) {
    const filter = document.createElement("label");
    const input = document.createElement("input");
    input.type = "checkbox";
    input.checked = true;
    input.addEventListener("change", () => {
      if (input.checked) enabledTypes.add(kind);
      else enabledTypes.delete(kind);
      updateConnectionVisibility();
    });
    filter.append(input, document.createTextNode(` ${kind}`));
    filters.append(filter);
  }
})();

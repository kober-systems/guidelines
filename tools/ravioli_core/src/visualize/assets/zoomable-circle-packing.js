(() => {
  const graphData = document.getElementById("graph-data");
  if (!graphData) return;
  const data = JSON.parse(graphData.textContent);
  const width = 928;
  const chart = d3.select("#chart");

  const escapeXml = (value) => String(value)
    .replace(/&/g, "&amp;").replace(/</g, "&lt;")
    .replace(/>/g, "&gt;").replace(/"/g, "&quot;").replace(/'/g, "&apos;");

  function graphmlFromHierarchy(root) {
    const nodes = root.descendants().slice(1);
    const pathFor = (node) => node.ancestors().reverse().map((ancestor) => ancestor.data.name);
    const ids = new Map(nodes.map((node, index) => [JSON.stringify(pathFor(node)), `n${index}`]));
    const edges = nodes.flatMap((source) => (source.data.connections || []).map((connection) => ({
      source, connection, target: ids.get(JSON.stringify(connection.to)),
    }))).filter((edge) => edge.target);
    const nodeXml = nodes.map((node) => {
      const id = ids.get(JSON.stringify(pathFor(node)));
      return `    <node id="${id}"><data key="path">${escapeXml(pathFor(node).join(" / "))}</data><data key="kind">${escapeXml(node.data.kind)}</data><data key="d0"><y:ShapeNode><y:Geometry x="${node.x - node.r}" y="${node.y - node.r}" width="${node.r * 2}" height="${node.r * 2}"/><y:NodeLabel>${escapeXml(node.data.name)}</y:NodeLabel><y:Shape type="ellipse"/></y:ShapeNode></data></node>`;
    });
    const edgeXml = edges.map(({ source, connection, target }, index) => `    <edge id="e${index}" source="${ids.get(JSON.stringify(pathFor(source)))}" target="${target}"><data key="kind">${escapeXml(connection.kind)}</data><data key="d1"><y:PolyLineEdge><y:Path sx="0.0" sy="0.0" tx="0.0" ty="0.0"/><y:LineStyle color="#999999" type="line" width="1.0"/><y:Arrows source="none" target="standard"/><y:EdgeLabel>${escapeXml(connection.kind)}</y:EdgeLabel></y:PolyLineEdge></data></edge>`);
    return `<?xml version="1.0" encoding="UTF-8"?>\n<graphml xmlns="http://graphml.graphdrawing.org/xmlns" xmlns:y="http://www.yworks.com/xml/graphml">\n  <key id="path" for="node" attr.name="path" attr.type="string"/>\n  <key id="kind" for="all" attr.name="kind" attr.type="string"/>\n  <key id="d0" for="node" yfiles.type="nodegraphics"/>\n  <key id="d1" for="edge" yfiles.type="edgegraphics"/>\n  <graph id="G" edgedefault="directed">\n${nodeXml.join("\n")}\n${edgeXml.join("\n")}\n  </graph>\n</graphml>`;
  }

  function downloadGraphml(root) {
    const link = document.createElement("a");
    link.href = URL.createObjectURL(new Blob([graphmlFromHierarchy(root)], { type: "application/graphml+xml" }));
    link.download = "code-graph.graphml";
    link.click();
    URL.revokeObjectURL(link.href);
  }

  const root = d3.pack().size([width, width]).padding(3)(d3.hierarchy(data).sum((node) => node.value || 0));
  document.getElementById("export-graphml").addEventListener("click", () => downloadGraphml(root));
  const svg = chart.append("svg").attr("viewBox", `${-width / 2} ${-width / 2} ${width} ${width}`).attr("role", "img").attr("aria-label", "Zoomable code graph");
  const byPath = new Map(root.descendants().map((node) => [JSON.stringify(node.ancestors().reverse().map((ancestor) => ancestor.data.name)), node]));
  const connections = root.descendants().flatMap((source) => (source.data.connections || []).flatMap((connection) => {
    const target = byPath.get(JSON.stringify(connection.to));
    return target ? [{ source, target, connection }] : [];
  }));
  const line = d3.line().curve(d3.curveBundle.beta(.85));
  const path = (edge, view) => line(edge.source.path(edge.target).map((node) => [(node.x - view[0]) * width / view[2], (node.y - view[1]) * width / view[2]]));
  const edges = svg.append("g").selectAll("path").data(connections).join("path").attr("class", (edge) => `connection ${(edge.connection.problematic || []).length ? "problematic" : ""}`);
  const node = svg.append("g").selectAll("circle").data(root.descendants().slice(1)).join("circle")
    .attr("fill", (item) => item.data.kind === "file" ? "hsl(274 65% 70% / .45)" : item.children ? "hsl(152 65% 35% / .22)" : "white")
    .on("click", (event, item) => { if (item.children && focus !== item) zoom(event, item); event.stopPropagation(); });
  const label = svg.append("g").selectAll("text").data(root.descendants()).join("text").text((item) => item.data.name);
  let focus = root;
  let view;
  svg.on("click", (event) => zoom(event, root));
  zoomTo([focus.x, focus.y, focus.r * 2]);
  function zoomTo(next) {
    view = next;
    const scale = width / next[2];
    edges.attr("d", (edge) => path(edge, next));
    node.attr("transform", (item) => `translate(${(item.x - next[0]) * scale},${(item.y - next[1]) * scale})`).attr("r", (item) => item.r * scale);
    label.attr("transform", (item) => `translate(${(item.x - next[0]) * scale},${(item.y - next[1]) * scale})`).style("display", (item) => item.parent === focus ? "inline" : "none");
  }
  function zoom(event, next) {
    focus = next;
    svg.transition().duration(event.altKey ? 7500 : 750).tween("zoom", () => {
      const interpolate = d3.interpolateZoom(view, [focus.x, focus.y, focus.r * 2]);
      return (time) => zoomTo(interpolate(time));
    });
  }
})();

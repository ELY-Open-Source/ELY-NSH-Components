//! Node graphs: which links join existing ports, and where a port sits on its node.

/// The ports of one node: its id and how many inputs and outputs it has.
pub struct Shape<'a> {
    pub id: &'a str,
    pub inputs: usize,
    pub outputs: usize,
}

/// One link: an output of one node to an input of another.
pub struct Wire<'a> {
    pub from: &'a str,
    pub output: usize,
    pub to: &'a str,
    pub input: usize,
}

/// For each link, the node indexes it joins, or `None` when a node or port is missing.
pub fn resolve(nodes: &[Shape], links: &[Wire]) -> Vec<Option<(usize, usize)>> {
    links
        .iter()
        .map(|l| {
            let from = nodes.iter().position(|n| n.id == l.from)?;
            let to = nodes.iter().position(|n| n.id == l.to)?;
            (l.output < nodes[from].outputs && l.input < nodes[to].inputs).then_some((from, to))
        })
        .collect()
}

/// The vertical centre of port row `index`, below a header `head` tall, rows `row` tall.
pub fn port_y(index: usize, head: f32, row: f32) -> f32 {
    head + row * (index as f32 + 0.5)
}

/// A node's height: its header and one row per port pair.
pub fn height(inputs: usize, outputs: usize, head: f32, row: f32) -> f32 {
    head + row * inputs.max(outputs).max(1) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_to_missing_nodes_or_ports_do_not_resolve() {
        let nodes = [
            Shape {
                id: "in",
                inputs: 0,
                outputs: 1,
            },
            Shape {
                id: "amp",
                inputs: 1,
                outputs: 1,
            },
        ];
        let wire = |from, output, to, input| Wire {
            from,
            output,
            to,
            input,
        };
        let links = [
            wire("in", 0, "amp", 0),
            wire("in", 1, "amp", 0),
            wire("in", 0, "amp", 1),
            wire("gone", 0, "amp", 0),
        ];
        assert_eq!(
            resolve(&nodes, &links),
            vec![Some((0, 1)), None, None, None]
        );
    }

    #[test]
    fn ports_centre_in_their_rows() {
        assert_eq!(port_y(0, 32.0, 24.0), 44.0);
        assert_eq!(port_y(2, 44.0, 44.0), 154.0);
        assert_eq!(height(1, 3, 32.0, 24.0), 104.0);
        assert_eq!(height(0, 0, 32.0, 24.0), 56.0);
    }
}

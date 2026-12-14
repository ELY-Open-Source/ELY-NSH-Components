// Act INDUSTRIES (bars 111-137): paper floods back; twenty industries, one a bar, each a machine of the base parts doing its task on the dot's landings; then the camera pulls back over all twenty, working at once.
(function () {
  const F = window.FILM, B = F.BEAT, at = F.at, IN = window.INDUSTRIES, { RISE, HERE } = window.PLAYS;
  const [BX, BY] = HERE, PX = 1400, PY = 960, START = 112, VIEW = 1.2, BREAK = at(138);
  const GX = BX + 1500, GY = BY;
  const place = (i) => { const row = Math.floor(i / 5), col = row % 2 ? 4 - (i % 5) : i % 5; return [GX + col * PX, GY + row * PY]; };
  const born = (i) => at(START + i);
  const mark = (i, c) => { const [x, y] = place(i), [dx, dy] = IN[i].marks[c]; return [x + dx, y + dy]; };
  const CENTRE = [GX + 2 * PX, GY + 1.5 * PY];
  const breakAt = (i) => BREAK + Math.hypot(place(i)[0] - CENTRE[0], place(i)[1] - CENTRE[1]) / 7000;

  // The dot: released from the wind-up, it walks into the first machine; four landings a machine, a bar each.
  F.land(RISE, 0.5);
  F.hops([[RISE, BX, BY], [at(111, 1), BX + 350, BY], [at(111, 2), BX + 700, BY], [at(111, 3), BX + 1050, BY], [born(0), ...mark(0, 0)]], { gravity: 0.5 });
  const tour = [];
  IN.forEach((_, i) => { for (let c = 0; c < 4; c++) tour.push([born(i) + c * B, ...mark(i, c)]); });
  // Bar 132 the last machine runs on as the camera pulls back; bars 133-136 back across sixteen, one a beat; bar 137 one leap to the centre.
  for (let c = 0; c < 4; c++) tour.push([at(132, c), ...mark(19, c)]);
  for (let j = 0; j < 16; j++) tour.push([at(133, j), ...mark(18 - j, j % 4)]);
  tour.push([at(137), ...mark(7, 0)]);
  F.hops(tour, { gravity: 0.7 });
  F.hops([[at(137), ...mark(7, 0)], [BREAK, ...CENTRE]], { gravity: 0.4, squash: 0.6 });

  const look = (i) => [place(i)[0], place(i)[1] - 110];
  F.move(RISE, born(0), ...look(0), VIEW, F.ease.inOut);
  IN.forEach((_, i) => { if (i) F.move(born(i) - B, born(i), ...look(i), VIEW); });
  F.move(at(132), at(134), ...CENTRE, 0.265, F.ease.inOut);

  F.act(RISE, BREAK + B, (g, t, P) => {
    IN.forEach((m, i) => {
      if (t < born(i)) return;
      const [x, y] = place(i), [mx, my] = m.marks[0], q = F.spring(t - born(i), "pop") * (1 - F.ease.in(F.span(t, breakAt(i), breakAt(i) + B / 2)));
      if (q <= 0) return;
      g.save();
      g.translate(x, y);
      F.scaled(g, mx, my, q, () => m.draw(g, t, born(i), P));
      g.restore();
    });
  });

  window.INDUSTRY_ACT = { place, CENTRE, BREAK, breakAt };
})();

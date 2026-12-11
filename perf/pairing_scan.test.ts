import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1597 PairingScan: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1597" } });
  await measure(app, "1597 PairingScan mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1597 PAIRINGSCAN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

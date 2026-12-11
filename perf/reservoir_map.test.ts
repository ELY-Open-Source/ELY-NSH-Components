import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2396 ReservoirMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2396" } });
  await measure(app, "2396 ReservoirMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2396 RESERVOIRMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

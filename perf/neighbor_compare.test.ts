import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2393 NeighborCompare: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2393" } });
  await measure(app, "2393 NeighborCompare mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2393 NEIGHBORCOMPARE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

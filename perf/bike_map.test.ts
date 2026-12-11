import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1767 BikeMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1767" } });
  await measure(app, "1767 BikeMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1767 BIKEMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

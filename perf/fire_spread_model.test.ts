import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2460 FireSpreadModel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2460" } });
  await measure(app, "2460 FireSpreadModel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2460 FIRESPREADMODEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

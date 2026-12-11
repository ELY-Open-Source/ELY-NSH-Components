import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2063 TopContentTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2063" } });
  await measure(app, "2063 TopContentTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2063 TOPCONTENTTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

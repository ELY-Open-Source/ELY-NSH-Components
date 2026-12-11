import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2306 OutageMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2306" } });
  await measure(app, "2306 OutageMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2306 OUTAGEMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

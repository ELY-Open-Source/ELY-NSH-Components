import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2143 RankProgress: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2143" } });
  await measure(app, "2143 RankProgress mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2143 RANKPROGRESS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

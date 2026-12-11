import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2144 SeasonPass: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2144" } });
  await measure(app, "2144 SeasonPass mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2144 SEASONPASS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1987 ContinueWatching: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1987" } });
  await measure(app, "1987 ContinueWatching mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1987 CONTINUEWATCHING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

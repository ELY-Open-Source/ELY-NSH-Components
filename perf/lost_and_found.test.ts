import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2499 LostAndFound: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2499" } });
  await measure(app, "2499 LostAndFound mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2499 LOSTANDFOUND");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

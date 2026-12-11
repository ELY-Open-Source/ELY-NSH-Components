import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0960 ReactionsBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0960" } });
  await measure(app, "0960 ReactionsBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0960 REACTIONSBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

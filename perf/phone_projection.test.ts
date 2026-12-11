import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1656 PhoneProjection: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1656" } });
  await measure(app, "1656 PhoneProjection mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1656 PHONEPROJECTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

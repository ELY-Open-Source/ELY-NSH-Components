import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0258 MentionInput: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0258" } });
  await measure(app, "0258 MentionInput mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0258 MENTIONINPUT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

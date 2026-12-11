import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1334 CountInToggle: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1334" } });
  await measure(app, "1334 CountInToggle mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1334 COUNTINTOGGLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

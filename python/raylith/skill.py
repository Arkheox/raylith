"""The guide for AI agents, which comes with the package."""
from pathlib import Path

SKILL = Path(__file__).parent / "skills" / "raylith"
#: Parts of the guide, by name.
TOPICS = {"raylith": SKILL / "SKILL.md", "recipe": SKILL / "references" / "recipe.md",
          "simulation": SKILL / "references" / "simulation.md"}


def skill_text(topic: str) -> str:
    return TOPICS[topic].read_text(encoding="utf-8")

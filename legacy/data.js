// Edit this file to customize axes, frameworks, or questions.
window.QUIZ_DATA = {
  "meta": {
    "title": "Axiom & Determinacy Compass",
    "subtitle": "Map your moral philosophy by how many starting assumptions you accept and how much precision you demand.",
    "version": "1.0",
    "xAxis": {
      "name": "Axiom Load",
      "left": "High Axioms",
      "right": "Low Axioms",
      "leftDesc": "Comfortable accepting heavy metaphysical, traditional, or unfalsifiable premises upfront.",
      "rightDesc": "Prefers minimal, lean starting assumptions backed by logic or direct evidence."
    },
    "yAxis": {
      "name": "Determinacy",
      "bottom": "Low Determinacy",
      "top": "High Determinacy",
      "bottomDesc": "Comfortable with ambiguity, gray zones, and context-driven judgment calls.",
      "topDesc": "Expects crisp, systematic, and decisive answers to moral edge cases."
    }
  },
  "frameworks": [
    {
      "name": "Traditionalist Catholicism / Natural Law",
      "x": -7.5,
      "y": 8.0,
      "quadrant": "High Axioms, High Determinacy",
      "desc": "Heavy upfront metaphysical axioms (natural teleology, Magisterium) that yield crisp, systematic rulings on most moral edge cases."
    },
    {
      "name": "Orthodox Marxism",
      "x": -7.0,
      "y": 6.5,
      "quadrant": "High Axioms, High Determinacy",
      "desc": "Relies on sweeping foundational premises (historical materialism) to produce a comprehensive, decisive moral and political framework."
    },
    {
      "name": "Classical Confucianism",
      "x": -5.5,
      "y": 6.0,
      "quadrant": "High Axioms, High Determinacy",
      "desc": "Grounded in cosmic harmony, filial hierarchy, and ritual order that prescribe clear duties for specific social roles."
    },
    {
      "name": "Utilitarianism",
      "x": 7.5,
      "y": 8.0,
      "quadrant": "Low Axioms, High Determinacy",
      "desc": "A minimalist single axiom (maximize net well-being) that insists on a calculable answer to every dilemma, even when it forces counterintuitive conclusions."
    },
    {
      "name": "Strict Logical Positivism",
      "x": 8.5,
      "y": 7.0,
      "quadrant": "Low Axioms, High Determinacy",
      "desc": "Strips assumptions down to bare empirical verification while demanding sharp, unambiguous boundaries on what is meaningful."
    },
    {
      "name": "Kantian Deontology",
      "x": 4.5,
      "y": 7.5,
      "quadrant": "Low Axioms, High Determinacy",
      "desc": "Derives strict, exceptionless moral duties from a single rational principle (the Categorical Imperative)."
    },
    {
      "name": "Egoism",
      "x": 7.0,
      "y": 5.5,
      "quadrant": "Low Axioms, High Determinacy",
      "desc": "Builds a clear, decisive ethical code from one lean premise: rational self-interest."
    },
    {
      "name": "Hobbesian Contractarianism",
      "x": 5.5,
      "y": 6.0,
      "quadrant": "Low Axioms, High Determinacy",
      "desc": "Starts from minimal assumptions about human survival and derives binding, explicit rules through a social contract."
    },
    {
      "name": "Traditional Protestantism",
      "x": 4.0,
      "y": -3.5,
      "quadrant": "Low Axioms, Low Determinacy",
      "desc": "Keeps foundational commitments lean (Scripture and core creeds) while accepting interpretive ambiguity and conscience on secondary issues."
    },
    {
      "name": "Atheist Moral Realism",
      "x": 6.5,
      "y": -5.0,
      "quadrant": "Low Axioms, Low Determinacy",
      "desc": "Holds that objective moral truths exist without heavy religious metaphysics, while accepting that edge cases require judgment rather than formulas."
    },
    {
      "name": "Classical Stoicism",
      "x": 3.5,
      "y": -2.5,
      "quadrant": "Low Axioms, Low Determinacy",
      "desc": "Focuses on a lean set of core virtues and rational self-mastery, relying on practical wisdom rather than an exhaustive rulebook."
    },
    {
      "name": "Neo-Aristotelian Virtue Ethics",
      "x": 3.0,
      "y": -4.5,
      "quadrant": "Low Axioms, Low Determinacy",
      "desc": "Centers ethics on character and practical wisdom (phronesis), accepting that right action depends heavily on context."
    },
    {
      "name": "Moral Pragmatism",
      "x": 7.5,
      "y": -7.0,
      "quadrant": "Low Axioms, Low Determinacy",
      "desc": "Minimalist on fixed axioms and comfortable treating moral rules as flexible tools tested by real-world experience."
    },
    {
      "name": "Eastern Orthodoxy",
      "x": -6.0,
      "y": -3.0,
      "quadrant": "High Axioms, Low Determinacy",
      "desc": "Rich theological and sacramental tradition that embraces apophatic mystery and pastoral economy over legalistic precision."
    },
    {
      "name": "Theological Liberalism",
      "x": -3.0,
      "y": -5.5,
      "quadrant": "High Axioms, Low Determinacy",
      "desc": "Retains broad spiritual and moral intuitions while loosening doctrinal precision and rigid rules."
    },
    {
      "name": "SBNR (Spiritual But Not Religious)",
      "x": -6.5,
      "y": -7.5,
      "quadrant": "High Axioms, Low Determinacy",
      "desc": "Carries a high load of unverified spiritual assumptions (karma, cosmic energy) with almost no binding rules or crisp answers."
    },
    {
      "name": "New Age",
      "x": -8.5,
      "y": -8.5,
      "quadrant": "High Axioms, Low Determinacy",
      "desc": "Maximum unfalsifiable metaphysical claims paired with maximum fluidity and minimal moral determinacy."
    }
  ],
  "questions": [
    {
      "id": 1,
      "tier": 30,
      "axis": "axiom",
      "dir": 1,
      "text": "A good moral system should rely on as few unproven assumptions as possible."
    },
    {
      "id": 2,
      "tier": 30,
      "axis": "axiom",
      "dir": -1,
      "text": "Some moral truths must be accepted on faith or tradition, even without proof."
    },
    {
      "id": 3,
      "tier": 30,
      "axis": "axiom",
      "dir": 1,
      "text": "If a moral rule cannot be backed by clear evidence or logic, we should drop it."
    },
    {
      "id": 4,
      "tier": 30,
      "axis": "axiom",
      "dir": -1,
      "text": "Human biology has a built-in purpose that sets strict moral limits."
    },
    {
      "id": 5,
      "tier": 30,
      "axis": "axiom",
      "dir": 1,
      "text": "I prefer a simple starting point over a complex web of sacred beliefs."
    },
    {
      "id": 6,
      "tier": 30,
      "axis": "axiom",
      "dir": -1,
      "text": "Ancient institutions carry wisdom that modern logic cannot replace."
    },
    {
      "id": 7,
      "tier": 30,
      "axis": "axiom",
      "dir": 1,
      "text": "Every core claim in my worldview should be open to testing and revision."
    },
    {
      "id": 8,
      "tier": 30,
      "axis": "axiom",
      "dir": -1,
      "text": "The universe has a spiritual order that guides right and wrong."
    },
    {
      "id": 9,
      "tier": 30,
      "axis": "axiom",
      "dir": 1,
      "text": "We should not add extra metaphysical beliefs when simpler explanations work."
    },
    {
      "id": 10,
      "tier": 30,
      "axis": "axiom",
      "dir": -1,
      "text": "A trustworthy authority is needed to tell us what our starting values should be."
    },
    {
      "id": 11,
      "tier": 30,
      "axis": "axiom",
      "dir": 1,
      "text": "I am uncomfortable holding beliefs that cannot be proven false."
    },
    {
      "id": 12,
      "tier": 30,
      "axis": "axiom",
      "dir": -1,
      "text": "Deep spiritual intuition is just as valid as formal logic."
    },
    {
      "id": 13,
      "tier": 30,
      "axis": "axiom",
      "dir": 1,
      "text": "Fewer starting premises make an ethical system stronger, not weaker."
    },
    {
      "id": 14,
      "tier": 30,
      "axis": "axiom",
      "dir": -1,
      "text": "Nature itself has a moral design that humans should not override."
    },
    {
      "id": 15,
      "tier": 30,
      "axis": "axiom",
      "dir": 1,
      "text": "If two theories explain morality equally well, the simpler one is better."
    },
    {
      "id": 16,
      "tier": 30,
      "axis": "determinacy",
      "dir": 1,
      "text": "A good moral system should give a clear yes-or-no answer to almost any dilemma."
    },
    {
      "id": 17,
      "tier": 30,
      "axis": "determinacy",
      "dir": -1,
      "text": "Many real-world moral questions have no single, obvious right answer."
    },
    {
      "id": 18,
      "tier": 30,
      "axis": "determinacy",
      "dir": 1,
      "text": "Moral gray areas are usually a sign that a framework is incomplete."
    },
    {
      "id": 19,
      "tier": 30,
      "axis": "determinacy",
      "dir": -1,
      "text": "I am comfortable living with uncertainty on tough ethical edge cases."
    },
    {
      "id": 20,
      "tier": 30,
      "axis": "determinacy",
      "dir": 1,
      "text": "Clear, binding rules are better than vague principles left to personal judgment."
    },
    {
      "id": 21,
      "tier": 30,
      "axis": "determinacy",
      "dir": -1,
      "text": "Good character and wisdom matter more than having a rule for every situation."
    },
    {
      "id": 22,
      "tier": 30,
      "axis": "determinacy",
      "dir": 1,
      "text": "Two honest people using the right moral system should always reach the same answer."
    },
    {
      "id": 23,
      "tier": 30,
      "axis": "determinacy",
      "dir": -1,
      "text": "Two wise people can share the same core values and still disagree on hard cases."
    },
    {
      "id": 24,
      "tier": 30,
      "axis": "determinacy",
      "dir": 1,
      "text": "An ethical code is not very useful if it cannot settle specific disputes."
    },
    {
      "id": 25,
      "tier": 30,
      "axis": "determinacy",
      "dir": -1,
      "text": "Trying to force a crisp rule onto every messy situation does more harm than good."
    },
    {
      "id": 26,
      "tier": 30,
      "axis": "determinacy",
      "dir": 1,
      "text": "I would rather bite a harsh bullet than leave a moral question unanswered."
    },
    {
      "id": 27,
      "tier": 30,
      "axis": "determinacy",
      "dir": -1,
      "text": "Context changes the right answer too much for strict formulas to work."
    },
    {
      "id": 28,
      "tier": 30,
      "axis": "determinacy",
      "dir": 1,
      "text": "Moral duties should be spelled out in detail so nobody has to guess."
    },
    {
      "id": 29,
      "tier": 30,
      "axis": "determinacy",
      "dir": -1,
      "text": "It is fine for an ethical framework to leave room for conscience and mystery."
    },
    {
      "id": 30,
      "tier": 30,
      "axis": "determinacy",
      "dir": 1,
      "text": "If a system cannot tell me what to do in a crisis, it has failed."
    },
    {
      "id": 31,
      "tier": 50,
      "axis": "axiom",
      "dir": 1,
      "text": "Extraordinary moral claims require extraordinary evidence."
    },
    {
      "id": 32,
      "tier": 50,
      "axis": "axiom",
      "dir": -1,
      "text": "Sacred texts or traditions should settle debates that reason cannot."
    },
    {
      "id": 33,
      "tier": 50,
      "axis": "axiom",
      "dir": 1,
      "text": "A moral rule is suspect if it only makes sense inside one specific religion."
    },
    {
      "id": 34,
      "tier": 50,
      "axis": "axiom",
      "dir": -1,
      "text": "Unseen cosmic forces or karma play a real role in moral justice."
    },
    {
      "id": 35,
      "tier": 50,
      "axis": "axiom",
      "dir": 1,
      "text": "I try to strip away every belief I cannot defend from first principles."
    },
    {
      "id": 36,
      "tier": 50,
      "axis": "axiom",
      "dir": -1,
      "text": "We inherit moral obligations from our ancestors, culture, or faith."
    },
    {
      "id": 37,
      "tier": 50,
      "axis": "axiom",
      "dir": 1,
      "text": "Saying 'that is just how nature works' is a weak moral argument."
    },
    {
      "id": 38,
      "tier": 50,
      "axis": "axiom",
      "dir": -1,
      "text": "There are higher spiritual truths that logic will never fully grasp."
    },
    {
      "id": 39,
      "tier": 50,
      "axis": "axiom",
      "dir": 1,
      "text": "I would rather have a tiny foundation I am sure of than a huge one I have to guess at."
    },
    {
      "id": 40,
      "tier": 50,
      "axis": "axiom",
      "dir": -1,
      "text": "Accepting a rich set of starting beliefs is a fair price for a meaningful worldview."
    },
    {
      "id": 41,
      "tier": 50,
      "axis": "determinacy",
      "dir": 1,
      "text": "Morality should work like math: plug in the facts and get the right answer."
    },
    {
      "id": 42,
      "tier": 50,
      "axis": "determinacy",
      "dir": -1,
      "text": "Moral judgment is more like an art than a science."
    },
    {
      "id": 43,
      "tier": 50,
      "axis": "determinacy",
      "dir": 1,
      "text": "Exceptions to moral rules should be rare and strictly defined."
    },
    {
      "id": 44,
      "tier": 50,
      "axis": "determinacy",
      "dir": -1,
      "text": "Almost every moral rule has exceptions that cannot be listed in advance."
    },
    {
      "id": 45,
      "tier": 50,
      "axis": "determinacy",
      "dir": 1,
      "text": "Ambiguity in ethics mostly gives people an excuse to do what they already want."
    },
    {
      "id": 46,
      "tier": 50,
      "axis": "determinacy",
      "dir": -1,
      "text": "Strict rulebooks often miss the human side of a moral dilemma."
    },
    {
      "id": 47,
      "tier": 50,
      "axis": "determinacy",
      "dir": 1,
      "text": "A complete worldview should tell you how to handle new technology right away."
    },
    {
      "id": 48,
      "tier": 50,
      "axis": "determinacy",
      "dir": -1,
      "text": "It is normal for ethics to take time and debate to catch up with new problems."
    },
    {
      "id": 49,
      "tier": 50,
      "axis": "determinacy",
      "dir": 1,
      "text": "I feel uneasy when my beliefs do not give me a definite verdict."
    },
    {
      "id": 50,
      "tier": 50,
      "axis": "determinacy",
      "dir": -1,
      "text": "Admitting 'I am not sure' is a healthy part of taking morality seriously."
    },
    {
      "id": 51,
      "tier": 75,
      "axis": "axiom",
      "dir": 1,
      "text": "If a tradition clashes with clear logic, the tradition should yield."
    },
    {
      "id": 52,
      "tier": 75,
      "axis": "axiom",
      "dir": -1,
      "text": "Some things are simply sacred and should not be questioned by cold logic."
    },
    {
      "id": 53,
      "tier": 75,
      "axis": "axiom",
      "dir": 1,
      "text": "Human bodies are tools we can safely improve, not sacred designs we cannot touch."
    },
    {
      "id": 54,
      "tier": 75,
      "axis": "axiom",
      "dir": -1,
      "text": "Every organ and biological drive has a natural purpose we must respect."
    },
    {
      "id": 55,
      "tier": 75,
      "axis": "axiom",
      "dir": 1,
      "text": "Moral philosophy should start with basic facts everyone can observe."
    },
    {
      "id": 56,
      "tier": 75,
      "axis": "axiom",
      "dir": -1,
      "text": "A moral system needs a grand story about the universe to hold together."
    },
    {
      "id": 57,
      "tier": 75,
      "axis": "axiom",
      "dir": 1,
      "text": "I distrust any system that asks me to accept dozens of unproven rules upfront."
    },
    {
      "id": 58,
      "tier": 75,
      "axis": "axiom",
      "dir": -1,
      "text": "Faith and mystery are essential foundations, not flaws to be removed."
    },
    {
      "id": 59,
      "tier": 75,
      "axis": "axiom",
      "dir": 1,
      "text": "Logical consistency is more important than keeping old customs alive."
    },
    {
      "id": 60,
      "tier": 75,
      "axis": "axiom",
      "dir": -1,
      "text": "Moral truth is woven into the fabric of creation in ways science cannot measure."
    },
    {
      "id": 61,
      "tier": 75,
      "axis": "axiom",
      "dir": 1,
      "text": "We should only treat a claim as a brute fact when we have no other choice."
    },
    {
      "id": 62,
      "tier": 75,
      "axis": "axiom",
      "dir": -1,
      "text": "Official teachings from a historic community outweigh my solo reasoning."
    },
    {
      "id": 63,
      "tier": 75,
      "axis": "axiom",
      "dir": -1,
      "text": "Everything happens for a deeper spiritual reason."
    },
    {
      "id": 64,
      "tier": 75,
      "axis": "determinacy",
      "dir": 1,
      "text": "If two moral duties clash, a good system must rank which one always wins."
    },
    {
      "id": 65,
      "tier": 75,
      "axis": "determinacy",
      "dir": -1,
      "text": "When two values collide, you just have to weigh them case by case."
    },
    {
      "id": 66,
      "tier": 75,
      "axis": "determinacy",
      "dir": 1,
      "text": "Clear boundaries prevent moral decay better than flexible guidelines."
    },
    {
      "id": 67,
      "tier": 75,
      "axis": "determinacy",
      "dir": -1,
      "text": "Fuzzy boundaries are fine as long as we know the core direction we are aiming for."
    },
    {
      "id": 68,
      "tier": 75,
      "axis": "determinacy",
      "dir": 1,
      "text": "Every action is clearly right, clearly wrong, or clearly neutral."
    },
    {
      "id": 69,
      "tier": 75,
      "axis": "determinacy",
      "dir": -1,
      "text": "Many actions sit in a genuine gray zone where no formula can decide."
    },
    {
      "id": 70,
      "tier": 75,
      "axis": "determinacy",
      "dir": 1,
      "text": "We need exact standards for right and wrong, not just 'be a good person.'"
    },
    {
      "id": 71,
      "tier": 75,
      "axis": "determinacy",
      "dir": -1,
      "text": "Focus on building good habits and the specific choices will mostly work themselves out."
    },
    {
      "id": 72,
      "tier": 75,
      "axis": "determinacy",
      "dir": 1,
      "text": "A moral principle is useless if people can interpret it five different ways."
    },
    {
      "id": 73,
      "tier": 75,
      "axis": "determinacy",
      "dir": -1,
      "text": "Broad principles are supposed to be adapted differently in different times and places."
    },
    {
      "id": 74,
      "tier": 75,
      "axis": "determinacy",
      "dir": 1,
      "text": "I want my ethical system to leave as little guesswork as possible."
    },
    {
      "id": 75,
      "tier": 75,
      "axis": "determinacy",
      "dir": -1,
      "text": "Over-defining every moral rule turns ethics into lifeless legalism."
    },
    {
      "id": 76,
      "tier": 100,
      "axis": "axiom",
      "dir": 1,
      "text": "I would rather trim my beliefs down than defend a claim I secretly doubt."
    },
    {
      "id": 77,
      "tier": 100,
      "axis": "axiom",
      "dir": -1,
      "text": "Modern thinkers are too quick to throw away ancient metaphysical truths."
    },
    {
      "id": 78,
      "tier": 100,
      "axis": "axiom",
      "dir": 1,
      "text": "You do not need a heavy theology to know that causing needless harm is wrong."
    },
    {
      "id": 79,
      "tier": 100,
      "axis": "axiom",
      "dir": -1,
      "text": "Without a deep spiritual or cosmic anchor, morality falls apart."
    },
    {
      "id": 80,
      "tier": 100,
      "axis": "axiom",
      "dir": 1,
      "text": "Unfalsifiable claims should stay out of serious ethical debates."
    },
    {
      "id": 81,
      "tier": 100,
      "axis": "axiom",
      "dir": -1,
      "text": "Some moral realities can only be felt or experienced, not argued."
    },
    {
      "id": 82,
      "tier": 100,
      "axis": "axiom",
      "dir": 1,
      "text": "Every extra assumption you add is another place your worldview can break."
    },
    {
      "id": 83,
      "tier": 100,
      "axis": "axiom",
      "dir": -1,
      "text": "A thin, minimalist worldview misses the richness of human existence."
    },
    {
      "id": 84,
      "tier": 100,
      "axis": "axiom",
      "dir": 1,
      "text": "If a rule exists only because 'an authority said so,' it needs a better reason."
    },
    {
      "id": 85,
      "tier": 100,
      "axis": "axiom",
      "dir": -1,
      "text": "Reverence for sacred order should come before personal skepticism."
    },
    {
      "id": 86,
      "tier": 100,
      "axis": "axiom",
      "dir": 1,
      "text": "Clear, simple principles beat elaborate doctrinal systems every time."
    },
    {
      "id": 87,
      "tier": 100,
      "axis": "axiom",
      "dir": -1,
      "text": "Cosmic energy, destiny, or divine design shapes our moral path."
    },
    {
      "id": 88,
      "tier": 100,
      "axis": "determinacy",
      "dir": 1,
      "text": "An ideal moral code could be written down like a clear operating manual."
    },
    {
      "id": 89,
      "tier": 100,
      "axis": "determinacy",
      "dir": -1,
      "text": "Life is too messy to fit inside any moral operating manual."
    },
    {
      "id": 90,
      "tier": 100,
      "axis": "determinacy",
      "dir": 1,
      "text": "Consistency demands that we follow our rules even when the result feels harsh."
    },
    {
      "id": 91,
      "tier": 100,
      "axis": "determinacy",
      "dir": -1,
      "text": "If a rule produces a cruel result, we should bend the rule rather than blindly obey it."
    },
    {
      "id": 92,
      "tier": 100,
      "axis": "determinacy",
      "dir": 1,
      "text": "Moral debates should end with a clear verdict, not 'it depends.'"
    },
    {
      "id": 93,
      "tier": 100,
      "axis": "determinacy",
      "dir": -1,
      "text": "'It depends' is often the most honest answer in ethics."
    },
    {
      "id": 94,
      "tier": 100,
      "axis": "determinacy",
      "dir": 1,
      "text": "Strong moral systems draw sharp lines that nobody can mistake."
    },
    {
      "id": 95,
      "tier": 100,
      "axis": "determinacy",
      "dir": -1,
      "text": "Trying to eliminate all ambiguity in morality is a fool's errand."
    },
    {
      "id": 96,
      "tier": 100,
      "axis": "determinacy",
      "dir": 1,
      "text": "When faced with a new moral issue, my framework gives me a fast, clear answer."
    },
    {
      "id": 97,
      "tier": 100,
      "axis": "determinacy",
      "dir": -1,
      "text": "I expect to wrestle with hard moral questions without always finding certainty."
    },
    {
      "id": 98,
      "tier": 100,
      "axis": "determinacy",
      "dir": 1,
      "text": "Rules without clear definitions are no better than having no rules at all."
    },
    {
      "id": 99,
      "tier": 100,
      "axis": "determinacy",
      "dir": -1,
      "text": "Wisdom means knowing when to apply a principle and when to hold back."
    },
    {
      "id": 100,
      "tier": 100,
      "axis": "determinacy",
      "dir": -1,
      "text": "A good moral framework guides your instincts rather than dictating every move."
    }
  ]
};

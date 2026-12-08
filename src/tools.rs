//! Extraction des outils dont parlent les reels : nom, catégorie, lien.
//!
//! ## Le problème que ce module résout
//!
//! Les reels enregistrés parlent presque tous d'outils : un dépôt GitHub, un
//! agent de code, un service d'IA. ReelScope savait condenser le texte et le
//! classer par thématique (« Tech & IA »), mais ne répondait pas à la question
//! qu'on se pose vraiment devant 1 300 transcriptions : **quels outils, et
//! lesquels valent le détour ?**
//!
//! Une thématique « Tech & IA » qui contient 400 reels ne trie rien. Sortir la
//! liste des outils nommés, avec le nombre de reels qui en parlent et le lien
//! quand il est donné, transforme la veille en catalogue utilisable.
//!
//! ## Pourquoi un catalogue fermé, et non une détection de noms propres
//!
//! La détection libre des majuscules sur du texte transcrit produit du bruit :
//! Whisper met une majuscule en début de phrase, et « Alors », « Juste »,
//! « Voilà » arrivent en tête. Mesuré sur le corpus : 400+ « noms » dont une
//! minorité seulement est un outil. Un catalogue explicite est reproductible,
//! auditable, et n'invente jamais un outil qui n'existe pas.
//!
//! Le prix est assumé : un outil absent du catalogue n'est pas vu. La liste est
//! une constante, donc extensible en une ligne — voir `TOOLS`.
//!
//! ## Ce qui est extrait du texte lui-même
//!
//! * les **liens** cités (github.com/…, les domaines en .ai/.io/.com…) ;
//! * les **étoiles GitHub** annoncées (« 38 000 stars »), qui sont le seul
//!   signal de qualité présent dans ces reels ;
//! * la **catégorie** de l'outil, qui sert à regrouper le catalogue.

use std::collections::BTreeMap;

/// Une famille d'outils. Sert de regroupement dans l'écran « Outils ».
pub const CATEGORIES: &[&str] = &[
    // Les blocs répondent à « à quoi ça sert », pas « quelle marque c'est ».
    // Un skill de design va dans Design même s'il s'installe dans Claude Code ;
    // sinon tout finit dans « Agents de code » et le classement ne dit rien.
    "Design",
    "Automatisation",
    "Agentique",
    "Sécurité",
    "Création & médias",
    "Veille & recherche",
    "Données & prospection",
    "Agents de code",
    "Modèles & IA",
    "Infrastructure",
    "Web & langages",
    // Noms cités mais non identifiés. Volontairement séparés : y ranger un outil
    // connu fausserait le classement par usage.
    "Découverts (à vérifier)",
];

/// Outils dont le nom a été **lu à l'image**, pas seulement entendu.
///
/// Le catalogue `TOOLS` fait confiance à Whisper pour l'orthographe, et Whisper
/// déforme les noms propres (« Maul » et « Mall » pour Mole, sur trois reels
/// différents). Une seconde passe visuelle sur les planches 2×2 a tranché ces
/// cas. Ce tableau garde la trace de ces verdicts : il ne sert pas à détecter
/// (c'est le rôle de `TOOLS`) mais à dire au lecteur **ce qui est attesté**.
///
/// (nom tel qu'il apparaît dans `TOOLS`, confiance, lien lu à l'écran)
pub const VERIFIES: &[(&str, &str, &str)] = &[
    ("Mole", "haute", "github.com/tw93/mole"),
    ("Modern Web Guidance", "haute", "github.com/GoogleChrome/modern-web-guidance"),
    ("100x Engineer Skill", "haute", "(annoncé en sous-titre, dépôt non lisible)"),
    ("Hallmark", "haute", "usehallmark.com"),
    ("SkillEvaluator", "haute", "github.com/NVIDIA/SkillEvaluator"),
    ("DesignTaste", "haute", "github.com/ethanplus/designtaste"),
    ("Scrolltide AI Studio", "haute", "github.com/scrolltide/ai-studio-skill"),
    ("Claude Security Audit", "haute", "github.com/anthropics/claude-code-security-audit"),
    ("MCP", "haute", "modelcontextprotocol.io"),
    ("Agent-Reach", "haute", "github.com/Panniantong/Agent-Reach"),
    ("HexStrike AI MCP", "haute", "github.com/0x4m4/hexstrike-ai"),
    ("n8n", "haute", "n8n.io"),
    ("Make", "haute", "make.com"),
    ("Zapier", "haute", "zapier.com"),
    ("Sellbird", "haute", "sellbird.ai"),
    ("izy Local", "haute", "(connecteur, pas de site lisible)"),
    ("OpenScreen", "haute", "github.com/vaddem/openscreen"),
    ("Annimate", "haute", "(annoncé en sous-titre, pas de lien)"),
    ("Matomo", "haute", "matomo.org"),
    ("Google Search Console", "haute", "search.google.com/search-console"),
    ("Cloudflare", "haute", "dash.cloudflare.com"),
    ("k6", "haute", "k6.io"),
    ("LLMs-from-scratch", "haute", "github.com/rasbt/LLMs-from-scratch"),
    ("AI Atlas", "haute", "aiatlas.codefirsttech.ai"),
    ("GLOSSOPETRAE", "haute", "github.com/elder-plinius/GLOSSOPETRAE"),
    ("Three.js", "haute", "threejs.org"),
    ("GSAP", "haute", "gsap.com"),
    ("Motion", "haute", "motion.dev"),
    ("R3F", "haute", "r3f.docs.pmnd.rs"),
    ("Lenis", "haute", "lenis.darkroom.engineering"),
    ("Lottie", "haute", "lottiefiles.com"),
    ("WebGL", "haute", "khronos.org/webgl"),
    ("Theatre.js", "haute", "theatrejs.com"),
    ("React Bits", "haute", "reactbits.dev"),
    ("Aceternity UI", "haute", "ui.aceternity.com"),
    ("21st.dev", "haute", "21st.dev"),
    ("getdesign.md", "haute", "getdesign.md"),
    ("BoardUI", "haute", "(bibliothèque vue en démo, dépôt non lisible)"),
    ("LocalSend", "haute", "localsend.org"),
    ("f-ck_data_brokers", "haute", "github.com/gary23w/f-ck_data_brokers"),
    ("Claude Red", "haute", "(classement à l'image, dépôt non lisible)"),
    ("Claude OSINT", "haute", "(classement à l'image, dépôt non lisible)"),
    ("Cybersecurity Skills", "haute", "(classement à l'image, dépôt non lisible)"),
    ("CTF Skills", "haute", "(classement à l'image, dépôt non lisible)"),
    ("Trail of Bits", "haute", "trailofbits.com"),
    ("Tirith", "haute", "(classement à l'image, dépôt non lisible)"),
    ("Raptor", "haute", "(classement à l'image, nom générique)"),
    ("Refactoring UI", "haute", "refactoringui.com"),
    ("Don't Make Me Think", "haute", "(livre de Steve Krug, cité comme skill)"),
    ("The Design of Everyday Things", "haute", "(livre de Don Norman, cité comme skill)"),
    ("Human Interface Guidelines", "haute", "developer.apple.com/design"),
    ("Lean UX", "haute", "(livre de Jeff Gothelf, cité comme skill)"),
("Spline", "haute", "spline.design"),
    ("Rive", "haute", "rive.app"),
    ("OGL", "haute", "github.com/oframe/ogl"),
    ("Magic UI", "haute", "magicui.design"),
    ("Shadcn UI", "haute", "ui.shadcn.com"),
    ("PixiJS", "haute", "pixijs.com"),
    ("p5.js", "haute", "p5js.org"),
    ("Babylon.js", "haute", "babylonjs.com"),
    ("Anime.js", "haute", "animejs.com"),
];

/// Ce que fait réellement un outil, en une phrase.
///
/// Renseigné après vérification du site ou du README officiel, jamais deviné
/// depuis le transcript : un reel dit « c'est trop bien » et pas « ça génère
/// des variantes de pages à partir d'un thème de 50 ». Sans cette phrase, un
/// nom classé par bloc reste une étiquette vide.
///
/// (nom tel qu'il apparaît dans TOOLS, fonction)
pub const FONCTIONS: &[(&str, &str)] = &[
    ("Mole", "Nettoie et désinstalle sur Mac/PC : cache, journaux, artefacts de build, analyse disque. Se lance en --dry-run avant d'effacer."),
    ("Hallmark", "Skill de design : pose des questions sur le matériau réel, choisit un des 50 thèmes et compose la page avant de coder."),
    ("Scrolltide AI Studio", "Skill de scroll narratif : caméra qui bouge, scène qui s'ouvre, tracé qui se dessine au défilement."),
    ("SkillEvaluator", "Contrôle qualité d'un skill avant publication : 500 règles statiques, scan sécurité, doublons, effet mesuré sur un agent."),
    ("Modern Web Guidance", "Skill Google qui injecte des consignes web modernes dans le contexte de l'agent pour éviter les API obsolètes."),
    ("DesignTaste", "Galerie de sites de design exposée en MCP : l'agent s'y réfère pour juger un rendu."),
    ("Unslop", "Dé-IA-lise un texte : mesure un score « à quel point ça sent l'IA » et réécrit jusqu'à le faire baisser."),
    ("n8n", "Automatisation par nodes, auto-hébergeable : relier services et API sans écrire de glue."),
    ("Make", "Automatisation visuelle de workflows multi-étapes entre applications."),
    ("Zapier", "Connecteur universel : un événement dans une app déclenche une action dans une autre."),
    ("Sellbird", "Boîte à outils commerciale pour agent : trouver les entreprises et l'interlocuteur, vérifier les emails, écrire, envoyer, prendre les rendez-vous."),
    ("Agent-Reach", "Donne à un agent le moyen d'atteindre des sources web pour sa veille."),
    ("k6", "Tests de charge en JavaScript : simuler des milliers d'utilisateurs sur une API."),
    ("Matomo", "Analytics auto-hébergé : trafic et comportement, sans envoyer les données à Google."),
    ("Google Search Console", "Requêtes, impressions, clics et erreurs d'indexation vus par Google."),
    ("OpenScreen", "Enregistreur d'écran open source pour faire des démos propres."),
    ("Synthesia", "Vidéos avec présentateur généré : on écrit le texte, on obtient une vidéo."),
    ("HexStrike AI MCP", "Serveur MCP de pentest : plus de 150 outils d'attaque exposés à l'agent."),
    ("f-ck_data_brokers", "Écrit et envoie des demandes de suppression RGPD/CCPA à plus de 700 courtiers, lit les réponses et escalade au régulateur."),
    ("Cloudflare", "Cache, DNS et protection d'un site devant l'origine."),
    ("LocalSend", "Envoi de fichiers entre appareils du même réseau, sans cloud."),
    ("WebGL", "Rendu 3D dans le navigateur, sans plugin."),
    ("Three.js", "Bibliothèque 3D du web, au-dessus de WebGL."),
    ("GSAP", "Animations web précises et chronométrées."),
    ("Lenis", "Défilement fluide et inertiel des pages."),
    ("Lottie", "Animations vectorielles légères exportées d'After Effects."),
    ("BoardUI", "Composants de tableau de bord prêts à l'emploi."),
    ("21st.dev", "Bibliothèque de composants d'interface pour agents de code."),
    ("getdesign.md", "Références de design en markdown, lues par l'agent."),
    ("Careerhound", "Suivi de candidatures : score CV/offre, réécriture du CV et de la lettre pour chaque poste."),
    ("VidIQ", "Statistiques et conseils pour YouTube : mots-clés, titres, concurrence."),
    ("WolframAlpha", "Moteur de calcul et de connaissances factuelles vérifiées."),
    ("LLMs-from-scratch", "Livre de Sebastian Raschka : construire un LLM étape par étape."),
    ("Pictory", "Découpe un texte ou un long format en courtes vidéos sous-titrées."),
    ("ElevenLabs", "Synthèse vocale et clonage de voix."),
    ("Animate", "Animations web prêtes à l'emploi."),
    ("Annimate", "Animations web prêtes à l'emploi."),
    ("Refactoring UI", "Livre de design converti en skill : espacement, couleurs, hiérarchie visuelle, pour éviter l'interface « générée par IA »."),
    ("Lean UX", "Livre de Jeff Gothelf converti en skill : tester les décisions de design au lieu d'en débattre."),
    ("Don't Make Me Think", "Livre de Steve Krug converti en skill : concevoir des interfaces qu'on comprend sans mode d'emploi."),
    ("The Design of Everyday Things", "Livre de Don Norman converti en skill : affordances et signifiants, pour que l'action évidente soit la bonne."),
    ("Human Interface Guidelines", "Règles d'interface d'Apple converties en skill : les principes derrière l'expérience iPhone."),
    ("Claude Red", "Skills web de sécurité : révéler les issues d'une app web avec Claude."),
    ("Claude Security Audit", "Audit de sécurité automatisé : l'agent relit une base de code et remonte les failles."),
("Spline", "Editeur 3D dans le navigateur : on modélise et on anime une scène, puis on l'exporte pour le web."),
    ("Rive", "Animations interactives pilotées par un état : un seul fichier, réagit au survol et au clic."),
    ("OGL", "Moteur WebGL minimaliste, sans dépendance : shaders et rendu 3D à la main."),
    ("Magic UI", "Composants d'interface animés prêts à coller dans un projet React."),
    ("Shadcn UI", "Composants copiés dans le projet (pas une dépendance) : on les possède et on les modifie."),
    ("PixiJS", "Rendu 2D rapide en WebGL : sprites, filtres et scènes pour jeux et animations."),
    ("p5.js", "Programmation créative en JavaScript : dessin, interactivité et art génératif."),
    ("Babylon.js", "Moteur 3D complet pour le web : scènes, physique, matériaux."),
    ("Anime.js", "Petite bibliothèque d'animation : cible n'importe quel CSS, SVG ou attribut."),
];

/// La fonction d'un outil, si elle a été établie.
pub fn fonction(nom: &str) -> Option<&'static str> {
    FONCTIONS
        .iter()
        .find(|(n, _)| *n == nom)
        .map(|(_, f)| *f)
}

/// Confiance et lien attestés pour un outil, s'il a été vérifié à l'image.
pub fn verif(nom: &str) -> Option<(&'static str, &'static str)> {
    VERIFIES
        .iter()
        .find(|(n, _, _)| *n == nom)
        .map(|(_, c, l)| (*c, *l))
}

/// Le catalogue : (nom affiché, catégorie, variantes reconnues).
///
/// Les variantes sont ce que Whisper produit réellement — « superbe base » pour
/// Supabase, « Olama » pour Ollama, « ChatGBT » pour ChatGPT. Les corriger ici
/// plutôt que dans le transcript garde la trace de ce qui a été dit.
const TOOLS: &[(&str, &str, &[&str])] = &[
    // --- agents de code ---
    ("Claude Code", "Agents de code", &["claude code", "cloudcode", "claude code"]),
    ("Cursor", "Agents de code", &["cursor", "curseur"]),
    ("Codex", "Agents de code", &["codex", "openai codex"]),
    ("GitHub Copilot", "Agents de code", &["copilot", "github copilot"]),
    ("Windsurf", "Agents de code", &["windsurf"]),
    ("Cline", "Agents de code", &["cline"]),
    ("Aider", "Agents de code", &["aider"]),
    ("Devin", "Agents de code", &["devin"]),
    ("Replit", "Agents de code", &["replit"]),
    ("Bolt", "Agents de code", &["bolt.new", "bolt new"]),
    ("Lovable", "Agents de code", &["lovable"]),
    ("v0", "Agents de code", &["v0.dev", "v0 dev"]),
    // --- modèles ---
    ("Claude", "Modèles & IA", &["claude", "anthropique", "anthropic"]),
    ("ChatGPT", "Modèles & IA", &["chatgpt", "chat gpt", "chatgbt", "chat gbt"]),
    ("GPT", "Modèles & IA", &["gpt", "gbt"]),
    ("Gemini", "Modèles & IA", &["gemini"]),
    ("Llama", "Modèles & IA", &["llama", "lama"]),
    ("Mistral", "Modèles & IA", &["mistral"]),
    ("DeepSeek", "Modèles & IA", &["deepseek", "deep seek"]),
    ("Qwen", "Modèles & IA", &["qwen"]),
    ("Kimi", "Modèles & IA", &["kimi"]),
    ("Grok", "Modèles & IA", &["grok"]),
    ("Perplexity", "Modèles & IA", &["perplexity"]),
    ("Ollama", "Modèles & IA", &["ollama", "olama"]),
    ("OpenRouter", "Modèles & IA", &["openrouter", "open router"]),
    ("Hugging Face", "Modèles & IA", &["hugging face", "huggingface"]),
    ("OpenAI", "Modèles & IA", &["openai"]),
    // --- agents & protocoles ---
    ("MCP", "Agentique", &["mcp", "model context protocol"]),
    ("LangChain", "Agentique", &["langchain", "lang chain"]),
    ("CrewAI", "Agentique", &["crewai", "crew ai"]),
    ("AutoGen", "Agentique", &["autogen"]),
    ("n8n", "Automatisation", &["n8n", "n 8 n"]),
    ("Make", "Automatisation", &["make.com", "integromat"]),
    ("Zapier", "Automatisation", &["zapier"]),
    ("Manus", "Agentique", &["manus"]),
    ("Claude Skills", "Agentique", &["claude skills", "agent skills"]),
    // --- infrastructure ---
    ("Supabase", "Infrastructure", &["supabase", "superbase", "super base", "soupabase", "base superbe"]),
    ("Firebase", "Infrastructure", &["firebase"]),
    ("Postgres", "Infrastructure", &["postgres", "postgresql", "post gre"]),
    ("Vercel", "Infrastructure", &["vercel", "versel", "versell"]),
    ("Cloudflare", "Infrastructure", &["cloudflare"]),
    ("Docker", "Infrastructure", &["docker"]),
    ("Kubernetes", "Infrastructure", &["kubernetes", "kuber netes"]),
    ("Netlify", "Infrastructure", &["netlify"]),
    ("Railway", "Infrastructure", &["railway"]),
    ("Stripe", "Infrastructure", &["stripe"]),
    // --- scraping & navigation ---
    ("Playwright", "Veille & recherche", &["playwright", "play right"]),
    ("Puppeteer", "Veille & recherche", &["puppeteer"]),
    ("Lightpanda", "Veille & recherche", &["lightpanda", "light pandab", "light panda"]),
    ("Selenium", "Veille & recherche", &["selenium"]),
    ("ScrapeGraph", "Veille & recherche", &["scrapegraph", "scrape graph"]),
    ("Firecrawl", "Veille & recherche", &["firecrawl", "fire crawl"]),
    ("Apify", "Veille & recherche", &["apify"]),
    // --- création ---
    ("Figma", "Création & médias", &["figma"]),
    ("Canva", "Création & médias", &["canva"]),
    ("Midjourney", "Création & médias", &["midjourney", "mid journey"]),
    ("Runway", "Création & médias", &["runway"]),
    ("Suno", "Création & médias", &["suno"]),
    ("HeyGen", "Création & médias", &["heygen", "hey gen"]),
    ("ElevenLabs", "Création & médias", &["elevenlabs", "eleven labs"]),
    ("Descript", "Création & médias", &["descript"]),
    ("CapCut", "Création & médias", &["capcut", "cap cut"]),
    ("Photoshop", "Création & médias", &["photoshop"]),
    ("Blender", "Création & médias", &["blender"]),
    ("Framer", "Création & médias", &["framer"]),
    ("Webflow", "Création & médias", &["webflow"]),
    ("ComfyUI", "Création & médias", &["comfyui", "comfy ui"]),
    // --- productivité ---
    ("Notion", "Infrastructure", &["notion"]),
    ("Obsidian", "Infrastructure", &["obsidian"]),
    ("Gmail", "Infrastructure", &["gmail"]),
    ("Slack", "Infrastructure", &["slack"]),
    ("Discord", "Infrastructure", &["discord"]),
    ("Telegram", "Infrastructure", &["telegram"]),
    ("Google Drive", "Infrastructure", &["google drive"]),
    ("Excel", "Infrastructure", &["excel"]),
    ("Airtable", "Infrastructure", &["airtable"]),
    // --- web & langages ---
    ("React", "Web & langages", &["react", "react js", "reactjs"]),
    ("Next.js", "Web & langages", &["next.js", "next js", "nextjs"]),
    ("Vue", "Web & langages", &["vue.js", "vue js", "vuejs"]),
    ("Svelte", "Web & langages", &["svelte"]),
    ("Tailwind", "Web & langages", &["tailwind"]),
    ("TypeScript", "Web & langages", &["typescript", "type script"]),
    ("JavaScript", "Web & langages", &["javascript", "java script"]),
    ("Python", "Web & langages", &["python"]),
    ("Rust", "Web & langages", &["rust"]),
    ("Django", "Web & langages", &["django", "djia"]),
    ("GraphQL", "Web & langages", &["graphql"]),
    ("SQL", "Web & langages", &["sql"]),
    // --- bibliothèques d'animation et de 3D web (lues à l'image, 2026-12-08) ---
    // Ajoutées après lecture visuelle du reel DgaprhGxfsr : les réels qui
    // énumèrent leur liste ne disent aucun verbe, ces noms n'entraient jamais.
    ("Spline", "Web & langages", &["spline"]),
    ("Rive", "Web & langages", &["rive"]),
    ("OGL", "Web & langages", &["ogl"]),
    ("Magic UI", "Web & langages", &["magic ui"]),
    ("Shadcn UI", "Web & langages", &["shadcn", "shad cn", "shadcn ui"]),
    ("PixiJS", "Web & langages", &["pixijs", "pixi.js", "pixyjs", "pixi"]),
    ("p5.js", "Web & langages", &["p5.js", "p5js", "p5 js"]),
    ("Babylon.js", "Web & langages", &["babylon.js", "babylonjs", "babylon js"]),
    ("Anime.js", "Web & langages", &["anime.js", "animejs", "anime js"]),
    ("GitHub", "Web & langages", &["github"]),
    // --- ajoutés depuis la lecture visuelle des 72 planches (2026-12-08) ---
    // Chaque entrée vient d'un nom lu à l'image, pas d'un mot entendu : c'est
    // ce qui corrige les déformations de Whisper (« Maul » / « Mall » pour Mole,
    // sur trois reels différents). Les variantes ambiguës sont ancrées sur leur
    // domaine (« make.com », « motion.dev ») : « make », « motion », « rive »,
    // « spline », « interfaces » sont des mots anglais courants et rempliraient
    // le catalogue de faux positifs.
    ("Mole", "Automatisation", &["mole", "tw93/mole", "maul", "mall"]),
    ("Modern Web Guidance", "Agentique", &["modern web guidance"]),
    ("100x Engineer Skill", "Agentique", &["100x engineer"]),
    ("Hallmark", "Design", &["hallmark", "usehallmark"]),
    ("SkillEvaluator", "Agentique", &["skillevaluator", "skill evaluator"]),
    ("DesignTaste", "Design", &["designtaste"]),
    ("Scrolltide AI Studio", "Design", &["scrolltide", "ai studio skill"]),
    ("Claude Security Audit", "Sécurité", &["claude-code-security-audit"]),
    ("MCP", "Agentique", &["model context protocol", " mcp "]),
    ("Agent-Reach", "Agentique", &["agent-reach", "agent reach"]),
    ("HexStrike AI MCP", "Sécurité", &["hexstrike"]),
    ("n8n", "Automatisation", &["n8n"]),
    ("Make", "Automatisation", &["make.com", "integromat"]),
    ("Zapier", "Automatisation", &["zapier"]),
    ("Sellbird", "Données & prospection", &["sellbird"]),
    ("izy Local", "Données & prospection", &["izy local"]),
    ("OpenScreen", "Création & médias", &["openscreen"]),
    ("Annimate", "Création & médias", &["annimate"]),
    ("Matomo", "Veille & recherche", &["matomo"]),
    ("Google Search Console", "Veille & recherche", &["search console"]),
    ("Cloudflare", "Infrastructure", &["cloudflare"]),
    ("k6", "Agentique", &["k6", "k6.io", "grafana k6"]),
    ("LLMs-from-scratch", "Modèles & IA", &["llms from scratch", "llms-from-scratch"]),
    ("AI Atlas", "Veille & recherche", &["aiatlas", "ai atlas"]),
    ("GLOSSOPETRAE", "Sécurité", &["glossopetrae"]),
    ("Three.js", "Web & langages", &["three.js", "threejs", "three js", "3js", "3 js"]),
    ("GSAP", "Web & langages", &["gsap", "g-sap", "g sap", "gee sap"]),
    ("Motion", "Web & langages", &["motion.dev", "framer motion", "motion"]),
    ("R3F", "Web & langages", &["react three fiber", "r3f", "react 3 fiber", "react3 fiber"]),
    ("Lenis", "Web & langages", &["lenis", "lennis", "leniss"]),
    ("Lottie", "Web & langages", &["lottie"]),
    ("WebGL", "Web & langages", &["webgl"]),
    ("Theatre.js", "Web & langages", &["theatre.js", "theatrejs", "theaterjs", "theater.js"]),
    ("React Bits", "Web & langages", &["react bits"]),
    ("Aceternity UI", "Web & langages", &["aceternity", "asternity"]),
    ("21st.dev", "Web & langages", &["21st.dev"]),
    ("getdesign.md", "Web & langages", &["getdesign.md"]),
    ("BoardUI", "Web & langages", &["boardui"]),
    ("LocalSend", "Automatisation", &["localsend"]),
    ("f-ck_data_brokers", "Sécurité", &["f-ck_data_brokers", "data brokers"]),
    // --- skills listés à l'image dans des classements (2026-12-08) ---
    // Reels « Top 10 Claude skills » et « 9 frameworks UI/UX » : le transcript
    // ne dit que le contenant, seule l'image porte les noms. Ceux qui suivent
    // sont assez spécifiques pour ne pas se confondre avec du vocabulaire
    // courant. Écartés volontairement : « Top Design », « Microinteractions »,
    // « Security Audit » (mots anglais ordinaires), et « CC Safety Net » /
    // « Android RE » (trop courts, sigles ambigus).
    ("Claude Red", "Sécurité", &["claude red"]),
    ("Claude OSINT", "Sécurité", &["claude osint", "claude osint skill"]),
    ("Cybersecurity Skills", "Sécurité", &["cybersecurity skills"]),
    ("CTF Skills", "Sécurité", &["ctf skills"]),
    ("Trail of Bits", "Sécurité", &["trail of bits"]),
    ("Tirith", "Sécurité", &["tirith"]),
    ("Raptor", "Sécurité", &["raptor skill"]),
    ("Refactoring UI", "Design", &["refactoring ui"]),
    (
        "Don't Make Me Think",
        "Création & médias",
        &["don't make me think", "dont make me think", "don t make me think"],
    ),
    (
        "The Design of Everyday Things",
        "Création & médias",
        &["design of everyday things"],
    ),
    (
        "Human Interface Guidelines",
        "Création & médias",
        &["human interface guidelines", "hig apple"],
    ),
    ("Lean UX", "Design", &["lean ux"]),
];

/// Le nombre d'outils connus du catalogue, cité dans les documents produits.
pub const CATALOG_SIZE: usize = TOOLS.len();

/// Un outil tel qu'il apparaît dans un reel.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ToolHit {
    /// Nom affiché (« Supabase »), jamais la variante entendue.
    pub name: String,
    /// Famille de l'outil.
    pub category: String,
    /// Nombre de reels distincts qui en parlent.
    pub reels: usize,
    /// Étoiles GitHub annoncées, la plus haute valeur rencontrée.
    pub stars: Option<u32>,
    /// « haute » ou « moyenne » quand le nom a été lu à l'image. `None` quand
    /// le catalogue le connaît mais que personne ne l'a vérifié visuellement.
    pub confiance: Option<&'static str>,
    /// Lien attesté à l'image, distinct des liens simplement cités à l'oral.
    pub officiel: Option<&'static str>,
    /// Ce que l'outil fait réellement, quand c'est établi.
    pub fonction: Option<&'static str>,
}

/// Un outil avec les reels qui le citent : c'est ce que l'écran « Outils »
/// affiche quand on déplie une ligne.
#[derive(Clone, Debug)]
pub struct ToolEntry {
    pub hit: ToolHit,
    /// Identifiants des reels qui en parlent, du plus récent au plus ancien.
    pub reel_ids: Vec<u64>,
    /// Tous les liens cités par ces reels — pas seulement un site officiel :
    /// ces reels disent rarement l'URL exacte, et l'utilisateur veut la liste
    /// brute à vérifier lui-même.
    pub links: Vec<String>,
}

/// Résultat de l'extraction pour un texte.
#[derive(Clone, Debug, Default)]
pub struct Extract {
    pub tools: Vec<(String, String)>,
    /// Pour chaque outil, les étoiles annoncées **à proximité de sa mention**.
    ///
    /// Prendre le maximum du reel entier donnait « Codex — 2 001 k étoiles » :
    /// le reel parlait de trois dépôts différents et le plus gros chiffre
    /// s'affichait partout. Un chiffre collé au mauvais outil est pire que pas
    /// de chiffre : il fait croire à une popularité qui n'existe pas.
    pub tool_stars: Vec<(String, u32)>,
    /// Pour chaque outil, les liens les plus proches de sa mention.
    pub tool_links: Vec<(String, Vec<String>)>,
}

/// Repère les outils qu'un texte présente sans qu'ils soient au catalogue.
///
/// Trois signaux, du plus sûr au plus large :
///
/// 1. **étoiles GitHub** — « Obscura [...] 36 000 étoiles sur GitHub » : le nom
///    capitalisé le plus proche du chiffre est un dépôt, par construction ;
/// 2. **verbe de présentation** — « ça s'appelle X », « il a créé Y », « voici Z » ;
/// 3. **domaine web** — « essayez machin.ai » : le nom sort du lien lui-même.
///
/// Le nom doit commencer par une majuscule et faire au moins trois caractères :
/// sans ces garde-fous, « Il » ou « Le » devenaient des outils. Les mots trop
/// courants sont écartés par une liste d'arrêt courte, volontairement limitée
/// aux mots qui apparaissent réellement en tête de phrase dans ces reels.
fn discover(text: &str) -> Vec<(String, String)> {
    const STOP: &[&str] = &[
        "il", "elle", "on", "nous", "vous", "ils", "elles", "je", "tu", "ce",
        "cette", "ces", "cet", "le", "la", "les", "un", "une", "des", "du",
        "de", "et", "ou", "mais", "donc", "car", "si", "quand", "alors",
        "voici", "voila", "voilà", "aujourd", "demain", "hier", "oui", "non",
        "bon", "ben", "bah", "ok", "okay", "donc", "bref", "après", "avant",
        "ensuite", "puis", "enfin", "déjà", "encore", "toujours", "jamais",
        "tout", "tous", "toute", "toutes", "plus", "moins", "très", "trop",
        "bien", "mal", "mieux", "aussi", "comme", "pour", "par", "sur", "sous",
        "avec", "sans", "dans", "chez", "vers", "entre", "depuis", "pendant",
        "instagram", "tiktok", "youtube", "reel", "reels", "video", "vidéo",
        "github", "google", "apple", "microsoft", "meta", "openai", "anthropic",
    ];

    /// Un candidat acceptable : capitalisé, assez long, pas un mot courant.
    fn acceptable(word: &str) -> bool {
        let w = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '-');
        if w.chars().count() < 3 || w.chars().count() > 24 {
            return false;
        }
        // Une élision apostrophée est du français, jamais un nom d'outil :
        // « C'est », « J'ai », « L'outil » sortaient en tête du catalogue.
        if w.contains('\'') || w.contains('’') {
            return false;
        }
        let mut chars = w.chars();
        let first = match chars.next() {
            Some(c) => c,
            None => return false,
        };
        if !first.is_uppercase() {
            return false;
        }
        // Un sigle tout en majuscules est accepté (GPT, RAG, LLM), et un nom
        // camelCase aussi (TrueColor, CodeWiki, ClaudeCode) : les noms d'outils
        // s'écrivent souvent ainsi. Le code rejetait auparavant TOUT mot à
        // majuscule interne, contrairement à ce que disait ce commentaire —
        // TrueColor et CodeWiki étaient donc invisibles. Le tri du bruit reste
        // assuré en aval par `lower_vocab` et la règle de corroboration.
        let all_caps = w.chars().filter(|c| c.is_alphabetic()).all(|c| c.is_uppercase());
        let _ = all_caps;
        let low = w.to_lowercase();
        if STOP.contains(&low.as_str()) {
            return false;
        }
        // Un verbe français à la deuxième personne du pluriel (« comptez »,
        // « allez », « utilisez », « testez ») est une consigne adressée au
        // spectateur, jamais un nom d'outil. La terminaison suffit à trancher,
        // ce qui évite d'allonger indéfiniment la liste ci-dessous.
        if low.chars().count() > 4 && low.ends_with("ez") {
            return false;
        }
        // Un mot français très courant en tête de phrase n'est pas un outil,
        // même capitalisé. Cette liste vise les tournures qui reviennent dans
        // les transcriptions orales, pas le vocabulaire général.
        const COMMON_FR: &[&str] = &[
            "cest", "c", "jai", "jaime", "donc", "apres", "aujourd", "hui",
            "comment", "pourquoi", "quoi", "qui", "quel", "quelle", "quels",
            "quelles", "cest", "sest", "nest", "nest", "cette", "celui",
            "celle", "ceux", "celles", "genre", "truc", "machin", "chose",
            "personne", "gens", "monde", "temps", "fois", "coup", "fait",
            "dire", "voir", "savoir", "peux", "peut", "faut", "va", "vas",
            "vais", "es", "est", "suis", "sont", "ete", "etait", "sera",
            "aussi", "autre", "autres", "meme", "seul", "seule", "premier",
            "premiere", "dernier", "derniere", "gros", "grosse", "petit",
            "petite", "grand", "grande", "nouveau", "nouvelle", "vrai",
            "vraie", "bonne", "meilleur", "meilleure", "gratuit", "gratuite",
            "simple", "facile", "rapide", "important", "possible", "exemple",
            "resultat", "probleme", "solution", "methode", "technique",
            "outil", "outils", "site", "page", "lien", "video", "chaine",
            "compte", "post", "story", "stories", "abonne", "abonnes",
            "merci", "salut", "hello", "bonjour", "bonsoir", "attention",
            "regarde", "regardez", "ecoute", "ecoutez", "note", "notez",
            "imagine", "imaginez", "teste", "testez", "franchement",
            "vraiment", "clairement", "concretement", "simplement",
        ];
        !COMMON_FR.contains(&low.as_str())
    }

    /// Extrait les mots capitalisés d'un fragment, dans l'ordre.
    fn caps_in(piece: &str) -> Vec<String> {
        piece
            .split(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == ':')
            .filter(|w| acceptable(w))
            .map(|w| {
                w.trim_matches(|c: char| !c.is_alphanumeric() && c != '-')
                    .to_string()
            })
            .filter(|w| !w.is_empty())
            .collect()
    }

    let mut out: Vec<(String, String)> = Vec::new();
    let mut push = |name: String, cat: &str| {
        if !out.iter().any(|(n, _): &(String, String)| n.eq_ignore_ascii_case(&name)) {
            out.push((name, cat.to_string()));
        }
    };

    // 1. Étoiles GitHub : le nom capitalisé le plus proche avant le chiffre.
    for sentence in split_sentences(text) {
        let low = sentence.to_lowercase();
        let has_gh = low.contains("github")
            || low.contains("git hub")
            || low.contains("dépôt")
            || low.contains("depot");
        let has_stars = low.contains("étoile")
            || low.contains("etoile")
            || low.contains("star")
            || parse_stars(&sentence).is_some();
        if has_gh && has_stars {
            for name in caps_in(&sentence) {
                push(name, "Agents de code");
            }
        }
    }

    // 2. Verbes de présentation : « ça s'appelle X », « voici X ».
    const CUES: &[&str] = &[
        "s'appelle",
        "s appel",
        "sa pelle",
        "se nomme",
        "appelé",
        "appele",
        "appelée",
        "il a créé",
        "elle a créé",
        "voici",
        "voila",
        "voilà",
        "utilise",
        "utiliser",
        "essayez",
        "essaye",
        "télécharge",
        "telecharge",
    ];
    let low_text = text.to_lowercase();
    for cue in CUES {
        let mut from = 0usize;
        while let Some(idx) = low_text[from..].find(cue) {
            let abs = from + idx;
            let after = &text[(abs + cue.len()).min(text.len())..];
            let window: String = after.chars().take(60).collect();
            if let Some(name) = caps_in(&window).into_iter().next() {
                push(name, "Découverts (à vérifier)");
            }
            from = abs + cue.len();
            if from >= low_text.len() {
                break;
            }
        }
    }

    // 3. Domaines web : « obscura.ai » donne « Obscura ».
    for link in extract_links(text) {
        let host = link
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .trim_start_matches("www.")
            .split('/')
            .next()
            .unwrap_or("")
            .to_string();
        if let Some(label) = host.split('.').next() {
            if label.chars().count() >= 3 && label.chars().count() <= 20 {
                let mut chars = label.chars();
                if let Some(f) = chars.next() {
                    if f.is_alphabetic() {
                        let pretty: String = f.to_uppercase().collect::<String>()
                            + chars.as_str();
                        push(pretty, "Découverts (à vérifier)");
                    }
                }
            }
        }
    }

    out
}

/// Réduit un texte à des mots comparables : minuscules, accents retirés,
/// ponctuation transformée en espaces, encadré d'espaces pour que les
/// recherches de mot entier ne dépendent pas des bords.
fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push(' ');
    let mut last_space = true;
    for raw in text.chars() {
        for lower in raw.to_lowercase() {
            let base = match lower {
                'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' => 'a',
                'ç' | 'ć' | 'č' => 'c',
                'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' => 'e',
                'ì' | 'í' | 'î' | 'ï' | 'ī' => 'i',
                'ñ' | 'ń' | 'ň' => 'n',
                'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' => 'o',
                'ù' | 'ú' | 'û' | 'ü' | 'ū' => 'u',
                'ý' | 'ÿ' => 'y',
                'ś' | 'š' | 'ş' => 's',
                'ź' | 'ż' | 'ž' => 'z',
                'ł' => 'l',
                'đ' | 'ď' => 'd',
                'ť' | 'ţ' => 't',
                'ř' => 'r',
                'ğ' => 'g',
                'œ' => 'o',
                'æ' => 'a',
                other => other,
            };
            // Le point est conservé : « next.js » et « make.com » en dépendent.
            if base.is_alphanumeric() || base == '.' || base == '+' || base == '#' {
                out.push(base);
                last_space = false;
            } else if !last_space {
                out.push(' ');
                last_space = true;
            }
        }
    }
    out.push(' ');
    out
}

/// Vrai si `needle` apparaît comme mot entier dans `hay` (déjà replié).
///
/// La comparaison est faite sur les caractères voisins plutôt que par
/// expression régulière : le projet n'a pas de dépendance `regex`, et une
/// recherche naïve trouverait « ia » dans « media » ou « gpt » dans « gptx ».
fn contains_word(hay: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    let mut from = 0;
    while let Some(pos) = hay[from..].find(needle) {
        let start = from + pos;
        let end = start + needle.len();
        if !hay.is_char_boundary(start) || !hay.is_char_boundary(end) {
            from = start + 1;
            continue;
        }
        let before_ok = start == 0
            || hay[..start]
                .chars()
                .next_back()
                .map(|c| !c.is_alphanumeric())
                .unwrap_or(true);
        let after_ok = end >= hay.len()
            || hay[end..]
                .chars()
                .next()
                .map(|c| !c.is_alphanumeric())
                .unwrap_or(true);
        if before_ok && after_ok {
            return true;
        }
        from = end.max(start + 1);
        if from >= hay.len() {
            break;
        }
        while from < hay.len() && !hay.is_char_boundary(from) {
            from += 1;
        }
    }
    false
}

/// Position de la première occurrence de `needle` comme mot entier, ou `None`.
fn find_word_pos(hay: &str, needle: &str) -> Option<usize> {
    if needle.is_empty() {
        return None;
    }
    let mut from = 0;
    while let Some(pos) = hay[from..].find(needle) {
        let start = from + pos;
        let end = start + needle.len();
        if !hay.is_char_boundary(start) || !hay.is_char_boundary(end) {
            from = start + 1;
            if from >= hay.len() {
                break;
            }
            continue;
        }
        let before_ok = start == 0
            || hay[..start]
                .chars()
                .next_back()
                .map(|c| !c.is_alphanumeric())
                .unwrap_or(true);
        let after_ok = end >= hay.len()
            || hay[end..]
                .chars()
                .next()
                .map(|c| !c.is_alphanumeric())
                .unwrap_or(true);
        if before_ok && after_ok {
            return Some(start);
        }
        from = end.max(start + 1);
        if from >= hay.len() {
            break;
        }
        while from < hay.len() && !hay.is_char_boundary(from) {
            from += 1;
        }
    }
    None
}

/// Toutes les mentions d'étoiles d'un texte replié : (position, valeur).
///
/// La position est celle du nombre, pas celle du mot « stars » : c'est le
/// nombre qui se trouve près du nom de l'outil.
fn star_positions(folded: &str) -> Vec<(usize, u32)> {
    let mut out: Vec<(usize, u32)> = Vec::new();
    let bytes = folded.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        // Repérer le mot « stars »/« étoiles » et remonter au nombre qui précède.
        let unit_hit = [" stars", " star", " etoiles", " etoile"]
            .iter()
            .filter_map(|u| folded[i..].find(u).map(|p| (i + p, u.len())))
            .min_by_key(|(p, _)| *p);
        let Some((upos, ulen)) = unit_hit else { break };
        // Remonter au nombre qui précède le mot, en ne joignant QUE le
        // séparateur de milliers.
        //
        // Le format des milliers est précis : un groupe de tête de 1 à 3
        // chiffres, puis des groupes de EXACTEMENT 3. « 2-5-2000-516 stars »
        // ne respecte pas ce format : concaténer ses jetons donnait 2 005 160
        // étoiles, chiffre inexistant. « 38 000 » et « 250 000 », eux, le
        // respectent, et ce sont ceux qu'on veut lire.
        let mut digits = String::new();
        let mut thousand = false;
        let mut cursor = upos;
        // D'abord le nombre collé au mot.
        while cursor > 0 && folded.as_bytes()[cursor - 1] == b' ' {
            cursor -= 1;
        }
        let first_end = cursor;
        while cursor > 0 && folded.as_bytes()[cursor - 1] != b' ' {
            cursor -= 1;
        }
        let first = &folded[cursor..first_end];
        let first_body = first.strip_suffix('k').unwrap_or(first);
        if !first_body.is_empty() && first_body.chars().all(|c| c.is_ascii_digit()) {
            if first.ends_with('k') {
                thousand = true;
            }
            digits.insert_str(0, first_body);
            // Étendre aux groupes de 3, tant que le dernier groupe lu fait
            // exactement 3 chiffres et que le groupe précédent en fait 1 à 3.
            let mut group_len = first_body.len();
            while group_len == 3 && digits.len() < 9 {
                let mut c = cursor;
                while c > 0 && folded.as_bytes()[c - 1] == b' ' {
                    c -= 1;
                }
                let end = c;
                while c > 0 && folded.as_bytes()[c - 1] != b' ' {
                    c -= 1;
                }
                let tok = &folded[c..end];
                if tok.is_empty() || !tok.chars().all(|ch| ch.is_ascii_digit()) {
                    break;
                }
                if tok.len() > 3 {
                    break;
                }
                digits.insert_str(0, tok);
                cursor = c;
                group_len = tok.len();
                if group_len < 3 {
                    break;
                }
            }
        }
        if let Ok(mut value) = digits.parse::<u32>() {
            if thousand {
                value = value.saturating_mul(1000);
            }
            // Un seuil écarte « 3 étoiles » dans une phrase quelconque.
            if value >= 100 {
                out.push((cursor, value));
            }
        }
        let next = upos + ulen;
        if next <= i {
            break;
        }
        i = next;
    }
    out
}

/// Lit un nombre d'étoiles annoncé : « 38 000 stars », « 2 700 étoiles »,
/// « 313k stars ».
///
/// Les transcriptions écrivent le séparateur de milliers de trois façons
/// (espace, espace insécable, virgule anglaise) et parfois abrègent en « k ».
/// Ne pas les traiter toutes perdait la moitié des mentions.
fn parse_stars(text: &str) -> Option<u32> {
    let folded = fold(text);
    star_positions(&folded)
        .into_iter()
        .map(|(_, v)| v)
        .max()
}

/// Relève les liens cités dans le texte.
///
/// On ne devine pas : seuls les domaines réellement prononcés sont retenus,
/// et `amara.org` est écarté — c'est le crédit des sous-titres automatiques,
/// présent dans 65 transcriptions, jamais un outil dont parle le reel.
pub fn extract_links(text: &str) -> Vec<String> {
    const TLDS: &[&str] = &[
        "com", "ai", "io", "app", "dev", "co", "org", "net", "so", "sh", "xyz", "to",
    ];
    const IGNORED: &[&str] = &["amara.org", "instagram.com", "youtube.com", "tiktok.com"];
    let folded = fold(text);
    let mut out: Vec<String> = Vec::new();
    for tok in folded.split_whitespace() {
        let t = tok.trim_matches('.');
        let Some(dot) = t.rfind('.') else { continue };
        let (head, tld) = t.split_at(dot);
        let tld = &tld[1..];
        if !TLDS.contains(&tld) || head.is_empty() {
            continue;
        }
        // Un domaine doit contenir au moins une lettre et pas d'espaces : le
        // repli produit « 21st.dev » (valide) mais aussi des bouts de phrase
        // ponctués comme « etc.com » — la longueur borne le bruit.
        if head.len() < 2 || head.len() > 40 || !head.chars().any(|c| c.is_alphabetic()) {
            continue;
        }
        // Un domaine ne commence pas par un chiffre isolé suivi d'un point
        // (fin de phrase numérotée : « 3.com »).
        if IGNORED.iter().any(|d| t.ends_with(d)) {
            continue;
        }
        let link = t.to_string();
        if !out.contains(&link) {
            out.push(link);
        }
    }
    out
}

/// Outils qui servent de **plateforme** dans ces reels, pas de sujet.
///
/// « GitHub » apparaît dans 159 reels sur 1 191 : c'est presque toujours le lieu
/// où le projet est hébergé (« 38 000 stars sur GitHub »), rarement ce dont on
/// parle. Les compter comme un outil concurrent rendait toute phrase ambiguë et
/// supprimait l'attribution des étoiles. Ils restent au catalogue et sont
/// comptés comme outils, mais n'entrent pas dans la règle « un seul outil nommé
/// dans la phrase ».
const PLATFORMS: &[&str] = &["GitHub"];

/// Extrait les outils, liens et étoiles d'un transcript.
///
/// Les étoiles et les liens sont attribués **phrase par phrase**, pas par
/// distance dans le reel entier. Deux raisons, apprises sur le corpus :
///
/// * un reel qui présente trois dépôts nomme « 38 000 stars » une fois, et la
///   proximité seule créditait les trois ;
/// * quand le projet présenté n'est pas au catalogue (« ECC »), le chiffre
///   allait au dernier outil connu cité à côté — ici Cursor recevait les
///   250 000 étoiles d'un autre projet.
///
/// La règle retenue est donc stricte : une étoile n'est rattachée à un outil que
/// si la phrase qui la contient ne nomme **qu'un seul** outil connu. Sinon on
/// préfère ne rien affirmer : un chiffre faux fait plus de dégâts qu'un chiffre
/// absent.
pub fn extract(text: &str) -> Extract {
    let folded = fold(text);
    let mut tools: Vec<(String, String)> = Vec::new();
    let mut positions: Vec<(String, usize)> = Vec::new();
    for (name, category, variants) in TOOLS {
        let mut best: Option<usize> = None;
        for v in *variants {
            if let Some(p) = find_word_pos(&folded, v) {
                best = Some(best.map_or(p, |b: usize| b.min(p)));
            }
        }
        if let Some(pos) = best {
            if !tools.iter().any(|(n, _)| n == name) {
                tools.push(((*name).to_string(), (*category).to_string()));
                positions.push(((*name).to_string(), pos));
            }
        }
    }

    // Outils découverts hors catalogue.
    //
    // Le catalogue figé ne connaît que les outils déjà recensés : « Obscura,
    // 36 000 étoiles sur GitHub » passait à la trappe. On repère donc aussi les
    // noms propres *présentés comme un outil* par le texte lui-même — nom
    // capitalisé suivi d'étoiles GitHub, d'un verbe de présentation, ou d'une
    // prise de parole à la première personne. Le contexte rend la découverte
    // prudente : un mot capitalisé isolé n'est pas retenu.
    let mut discovered: Vec<(String, String)> = Vec::new();
    for (name, category) in discover(text) {
        if !tools.iter().any(|(n, _)| n.eq_ignore_ascii_case(&name)) {
            tools.push((name.clone(), category.clone()));
            discovered.push((name, category));
        }
    }

    // Attribution phrase par phrase.
    let mut tool_stars: Vec<(String, u32)> = Vec::new();
    let mut tool_links: Vec<(String, Vec<String>)> = Vec::new();

    // Un nom découvert par son domaine porte ce domaine comme preuve : c'est
    // le lien le plus direct qu'on ait entre le nom et le reel. Sans cette
    // attribution, « Syllabi » (syllabi.io) arrivait sans lien et la règle de
    // corroboration le jetait — un outil cité avec son adresse restait
    // invisible dans le catalogue.
    let liens_domaines = extract_links(text);
    for (name, _) in &discovered {
        let cle = name.to_lowercase();
        let proches: Vec<String> = liens_domaines
            .iter()
            .filter(|l| {
                l.split('.')
                    .next()
                    .map(|label| label.eq_ignore_ascii_case(&cle))
                    .unwrap_or(false)
            })
            .cloned()
            .collect();
        if !proches.is_empty() {
            tool_links.push((name.clone(), proches));
        }
    }
    for sentence in split_sentences(text) {
        let sfold = fold(&sentence);
        let mut named: Vec<String> = Vec::new();
        for (name, _, variants) in TOOLS {
            if PLATFORMS.contains(name) {
                continue;
            }
            if variants.iter().any(|v| contains_word(&sfold, v)) && !named.iter().any(|n| n == name)
            {
                named.push((*name).to_string());
            }
        }
        if named.is_empty() {
            continue;
        }
        // Un seul outil nommé dans la phrase : le chiffre et les liens lui
        // appartiennent sans ambiguïté.
        if named.len() == 1 {
            let name = &named[0];
            if let Some(v) = parse_stars(&sentence) {
                if let Some((_, existing)) = tool_stars.iter_mut().find(|(n, _)| n == name) {
                    *existing = (*existing).max(v);
                } else {
                    tool_stars.push((name.clone(), v));
                }
            }
            let links = extract_links(&sentence);
            if !links.is_empty() {
                match tool_links.iter_mut().find(|(n, _)| n == name) {
                    Some((_, v)) => {
                        for l in links {
                            if !v.contains(&l) {
                                v.push(l);
                            }
                        }
                    }
                    None => tool_links.push((name.clone(), links)),
                }
            }
        }
    }

    tools.dedup();
    Extract {
        tools,
        tool_stars,
        tool_links,
    }
}

/// Découpe un texte en phrases pour attribuer chiffres et liens.
///
/// Un point ne termine une phrase que s'il est suivi d'un blanc ou de la fin du
/// texte : sans cette règle, « next.js » et « github.com » coupaient la phrase
/// en deux et l'outil se retrouvait séparé de son chiffre.
fn split_sentences(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = text.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        cur.push(*c);
        let hard = matches!(c, '!' | '?' | '…' | '\n');
        let soft = *c == '.'
            && chars
                .get(i + 1)
                .map(|n| n.is_whitespace())
                .unwrap_or(true);
        if hard || soft {
            let s = std::mem::take(&mut cur);
            if !s.trim().is_empty() {
                out.push(s);
            }
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

/// Construit le catalogue : chaque outil avec le nombre de reels qui en parlent.
///
/// `entries` est la liste (id, texte) des reels transcrits. Le comptage se fait
/// sur les reels distincts, pas sur les occurrences : un reel qui répète
/// « Claude » dix fois ne pèse pas dix fois plus qu'un autre.
///
/// Renvoie aussi les reels et les liens de chaque outil : sans eux, une ligne
/// « Supabase — 3 reels » ne dit pas lesquels, donc ne sert à rien.
/// Construit le vocabulaire des mots vus en minuscules dans le corpus.
///
/// Sert à distinguer un nom propre d'un mot ordinaire capitalisé en début de
/// phrase. « Maintenant », « Juste », « Open », « Agent », « This » sortaient
/// comme des outils parce qu'ils ouvrent des phrases ; tous existent aussi en
/// minuscule dans les transcriptions, ce qui les trahit. Un vrai nom d'outil
/// (« Obscura », « Devswarm », « Hagen ») n'apparaît jamais en minuscule isolé.
///
/// Les jetons contenant un point sont ignorés : ils viennent d'un domaine
/// (« devswarm.ai ») et ne disent rien de l'usage courant du mot.
fn lower_vocab(texts: &[(u64, String)]) -> std::collections::HashSet<String> {
    let mut set = std::collections::HashSet::new();
    for (_, text) in texts {
        for raw in text.split(|c: char| c.is_whitespace() || c == ',' || c == ';') {
            let w = raw.trim_matches(|c: char| {
                !c.is_alphanumeric() && c != '-' && c != '\'' && c != '’'
            });
            if w.is_empty() || w.contains('.') || w.contains('/') {
                continue;
            }
            let alpha = w.chars().filter(|c| c.is_alphabetic()).count();
            if alpha < 3 || alpha * 2 < w.chars().count() {
                continue;
            }
            // On n'enregistre que les formes réellement minuscules : une forme
            // capitalisée ailleurs ne doit pas se disqualifier elle-même.
            if w.chars().next().map(|c| c.is_lowercase()).unwrap_or(false) {
                set.insert(w.to_lowercase());
            }
        }
    }
    set
}

/// Toutes les mentions brutes, avant tout filtrage.
///
/// Sert au diagnostic : c'est la différence entre ce que la détection trouve
/// et ce que le catalogue garde qui dit si un écran vide vient de la détection
/// ou du filtrage.
pub fn extract_all(entries: &[(u64, String)]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (_, text) in entries {
        for (name, category) in extract(text).tools {
            out.push((name, category));
        }
    }
    out
}

/// Noms d'outils lus à l'image, par code de réel.
///
/// Les réels qui énumèrent une liste ne disent aucun verbe : le texte laisse
/// passer 4 noms sur 20, et Whisper déforme les autres (« 3JS », « Asternity »,
/// « TheaterJS »). Seule l'image tranche. Ce fichier est la trace de ces
/// lectures, tenue hors de l'application parce qu'elle demande un œil humain.
pub fn charge_noms_verifies() -> std::collections::BTreeMap<String, Vec<String>> {
    let mut out = std::collections::BTreeMap::new();
    let path = crate::model::data_dir().join("noms_verifies.json");
    let Ok(text) = std::fs::read_to_string(&path) else {
        return out;
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
        return out;
    };
    if let Some(obj) = v.as_object() {
        for (code, entry) in obj {
            let mut noms: Vec<String> = Vec::new();
            for cle in ["noms_image", "noms_transcript_seulement"] {
                if let Some(arr) = entry.get(cle).and_then(|a| a.as_array()) {
                    for n in arr {
                        if let Some(s) = n.as_str() {
                            if !noms.iter().any(|x| x.eq_ignore_ascii_case(s)) {
                                noms.push(s.to_string());
                            }
                        }
                    }
                }
            }
            if !noms.is_empty() {
                out.insert(code.clone(), noms);
            }
        }
    }
    out
}

/// Combien de fois un nom apparaît capitalisé vs en minuscule dans le corpus.
///
/// Sert à trancher les noms qui sont aussi des mots ordinaires. « Motion »
/// désigne une bibliothèque d'animation dans une liste de 20 outils, et le
/// mouvement de la caméra dans une phrase. Ajouter le nom à TOOLS ne suffit
/// pas à les distinguer : c'est l'usage majoritaire qui décide.
///
/// Les jetons contenant un point ou une barre oblique sont ignorés : ils
/// viennent d'un domaine ou d'un chemin et ne disent rien de la casse usuelle.
fn compte_casse(entries: &[(u64, String)], nom: &str) -> (usize, usize) {
    let mut cap = 0usize;
    let mut low = 0usize;
    let cible = nom.to_lowercase();
    for (_, text) in entries {
        for raw in text.split(|c: char| c.is_whitespace() || c == ',' || c == '.' || c == ';') {
            let w = raw.trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != '+');
            if w.is_empty() || w.contains('.') || w.contains('/') {
                continue;
            }
            if !w.eq_ignore_ascii_case(&cible) {
                continue;
            }
            if w.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) {
                cap += 1;
            } else {
                low += 1;
            }
        }
    }
    (cap, low)
}

pub fn catalogue(entries: &[(u64, String)]) -> Vec<ToolEntry> {
    catalogue_avec_verifies(entries, &charge_noms_verifies(), |_| String::new())
}

/// Variante testable : les noms vérifiés à l'image et la fonction qui rend le
/// code d'un réel sont injectés, pour qu'un test n'ait pas à toucher le disque.
pub fn catalogue_avec_verifies<F>(
    entries: &[(u64, String)],
    verifies: &std::collections::BTreeMap<String, Vec<String>>,
    code_de: F,
) -> Vec<ToolEntry>
where
    F: Fn(u64) -> String,
{
    let mut map: BTreeMap<String, ToolEntry> = BTreeMap::new();
    for (id, text) in entries {
        let found = extract(text);
        for (name, category) in found.tools {
            let (confiance, officiel) = match verif(&name) {
                Some((c, l)) => (Some(c), Some(l)),
                None => (None, None),
            };
            let fonction = fonction(&name);
            let entry = map.entry(name.clone()).or_insert_with(|| ToolEntry {
                hit: ToolHit {
                    name: name.clone(),
                    category,
                    reels: 0,
                    stars: None,
                    confiance,
                    officiel,
                    fonction,
                },
                reel_ids: Vec::new(),
                links: Vec::new(),
            });
            entry.hit.reels += 1;
            entry.reel_ids.push(*id);
            // Étoiles rattachées à CET outil dans ce reel, pas au maximum du
            // reel : c'est ce qui évite « Codex — 2 001 k étoiles », chiffre
            // qui appartenait en réalité à un autre dépôt du même reel.
            if let Some((_, s)) = found.tool_stars.iter().find(|(n, _)| n == &name) {
                entry.hit.stars = Some(entry.hit.stars.map_or(*s, |b: u32| b.max(*s)));
            }
            // Idem pour les liens : ceux cités à proximité de la mention.
            if let Some((_, links)) = found.tool_links.iter().find(|(n, _)| n == &name) {
                for link in links {
                    if !entry.links.contains(link) {
                        entry.links.push(link.clone());
                    }
                }
            }
        }
    }
    // Canal visuel : un nom lu à l'image entre au catalogue même si le texte ne
    // le nomme pas. Il arrive avec la preuve la plus forte qu'on ait — un œil
    // humain l'a lu à l'écran — donc il échappe au filtre de corroboration.
    for (id, _text) in entries {
        let code = code_de(*id);
        let Some(noms) = verifies.get(&code) else {
            continue;
        };
        for nom in noms {
            // Le nom tel que lu à l'image prime : il corrige « Asternity » en
            // « Aceternity UI » sans effacer la variante entendue.
            let (categorie, fonction) = match TOOLS.iter().find(|(n, _, _)| n == nom) {
                Some((n, c, _)) => ((*c).to_string(), fonction(n)),
                None => ("Découverts (à vérifier)".to_string(), None),
            };
            let entry = map.entry(nom.clone()).or_insert_with(|| ToolEntry {
                hit: ToolHit {
                    name: nom.clone(),
                    category: categorie,
                    reels: 0,
                    stars: None,
                    confiance: Some("haute"),
                    officiel: verif(nom).map(|(_, l)| l),
                    fonction,
                },
                reel_ids: Vec::new(),
                links: Vec::new(),
            });
            if !entry.reel_ids.contains(id) {
                entry.hit.reels += 1;
                entry.reel_ids.push(*id);
            }
        }
    }

    let mut out: Vec<ToolEntry> = map.into_values().collect();
    // Un outil découvert hors catalogue doit être corroboré. Trois règles, dans
    // cet ordre :
    //
    // 1. le catalogage explicite n'est jamais filtré : un outil connu reste
    //    affiché même cité une seule fois ;
    // 2. un nom vu en minuscule ailleurs dans le corpus est un mot ordinaire
    //    capitalisé en début de phrase, pas un outil ;
    // 3. sans preuve forte (étoiles GitHub, lien web), il faut le voir dans au
    //    moins deux reels — une mention unique peut être un prénom ou une
    //    marque citée en passant.
    let known: Vec<&str> = TOOLS.iter().map(|(n, _, _)| *n).collect();
    let lower = lower_vocab(entries);
    out.retain(|e| {
        if known.iter().any(|k| k.eq_ignore_ascii_case(&e.hit.name)) {
            // Un outil du catalogue n'est jamais filtré… sauf si le corpus
            // emploie le mot en minuscule plus souvent qu'en majuscule. C'est
            // le cas de « Motion » et « Spline » : ajoutés à TOOLS pour les
            // réels-listes, ils réapparaissaient dans « le motion de la
            // caméra » ou « la spline du tracé ». Les compter tranche.
            let (cap, low) = compte_casse(entries, &e.hit.name);
            return low <= cap;
        }
        if lower.contains(&e.hit.name.to_lowercase()) {
            return false;
        }
        // Cinquième preuve : lu à l'image. Aucun filtre ne s'y applique — c'est
        // la seule source qui ne dépend pas de la qualité de Whisper.
        (e.hit.confiance == Some("haute") && e.hit.officiel.is_some())
            || e.hit.reels >= 2
            || e.hit.stars.is_some()
            || !e.links.is_empty()
            || e.hit.fonction.is_some()
    });
    // Les outils les plus cités d'abord ; à égalité, les étoiles tranchent
    // (un dépôt à 38 000 étoiles mérite de passer devant un projet obscur).
    out.sort_by(|a, b| {
        b.hit
            .reels
            .cmp(&a.hit.reels)
            .then(b.hit.stars.unwrap_or(0).cmp(&a.hit.stars.unwrap_or(0)))
            .then(a.hit.name.cmp(&b.hit.name))
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_outil_decouvert_n_est_pas_jeté_par_la_famille() {
        // « Outils découverts » était produite par discover() sans figurer dans
        // CATEGORIES : 19 outils calculés, jamais affichés. Le test vérifie
        // qu'un nom découvert tombe dans une famille réellement affichée.
        let e = extract("C'est appelé TrueColor, un outil gratuit.");
        assert!(!e.tools.is_empty(), "extract ne trouve rien : {:?}", e.tools);
        let entries = vec![
            (1u64, "C'est appelé TrueColor, un outil gratuit.".to_string()),
            (2u64, "C'est appelé TrueColor, encore.".to_string()),
        ];
        let cat = catalogue(&entries);
        assert!(!cat.is_empty(), "aucun outil retenu");
        for t in &cat {
            assert!(
                CATEGORIES.contains(&t.hit.category.as_str()),
                "{} range dans la famille « {} », absente de CATEGORIES : invisible à l'écran",
                t.hit.name,
                t.hit.category
            );
        }
    }

    #[test]
    fn un_domaine_cite_apparait_dans_le_catalogue() {
        // « syllabi.io » et « copy.ai » sont cités dans les transcripts et
        // n'ont jamais figuré dans TOOLS. Découverts par discover(), ils
        // tombaient dans une famille absente de CATEGORIES : calculés puis
        // jetés à l'affichage. Le domaine seul doit suffire à les retenir —
        // la règle « au moins deux reels » ne s'applique pas quand un lien
        // est cité : c'est la preuve la plus forte qu'on ait.
        let entries = vec![(
            1u64,
            "Va voir syllabi.io et copy.ai, c'est gratuit.".to_string(),
        )];
        let cat = catalogue(&entries);
        assert!(!cat.is_empty(), "extract_links n'a rien retenu du texte");
        for t in &cat {
            assert!(
                CATEGORIES.contains(&t.hit.category.as_str()),
                "{} range dans une famille absente de CATEGORIES : {}",
                t.hit.name,
                t.hit.category
            );
        }
    }

    #[test]
    fn les_skills_listes_a_l_image_sont_reconnus() {
        // Ces noms ne viennent que de l'image : le transcript du reel
        // « Top 10 Claude skills » est « (upbeat music) ». Sans eux, le reel
        // le plus dense du corpus ne produisait aucun outil.
        let t = "Security Audit, Cybersecurity Skills, Claude Red, Claude OSINT, \
                 Trail of Bits, Tirith, CTF Skills. Refactoring UI, Lean UX, \
                 Human Interface Guidelines, Don't Make Me Think.";
        let e = extract(t);
        let noms: Vec<&str> = e.tools.iter().map(|(n, _)| n.as_str()).collect();
        for attendu in [
            "Claude Red",
            "Claude OSINT",
            "Cybersecurity Skills",
            "Trail of Bits",
            "Tirith",
            "CTF Skills",
            "Refactoring UI",
            "Lean UX",
            "Human Interface Guidelines",
            "Don't Make Me Think",
        ] {
            assert!(noms.contains(&attendu), "{attendu} manquant, vu {noms:?}");
        }
    }

    #[test]
    fn le_catalogue_porte_la_confiance_jusqu_a_l_ecran() {
        // C'est ce que lit la pastille « ✓ vérifié » de l'écran Outils. Tester
        // ici plutôt que sur une capture : le rendu peut etre scrolle, la
        // donnee non.
        let entries = vec![
            (1u64, "Il s'appelle Maul, sur GitHub.".to_string()),
            (2u64, "Avec Cursor on va vite.".to_string()),
        ];
        let cat = catalogue(&entries);
        let mole = cat.iter().find(|t| t.hit.name == "Mole").expect("Mole absent");
        assert_eq!(mole.hit.confiance, Some("haute"), "Mole doit etre marque verifie");
        assert!(mole.hit.officiel.unwrap_or("").contains("tw93/mole"));
        let cursor = cat.iter().find(|t| t.hit.name == "Cursor").expect("Cursor absent");
        assert_eq!(cursor.hit.confiance, None, "Cursor n'a pas ete verifie a l'image");
    }

    #[test]
    fn mole_est_trouve_meme_deforme_par_whisper() {
        // Cas reel : le transcript dit « Il s'appelle Maul » pour Mole. Sans
        // les variantes deformees, le nom verifie a l'image resterait
        // introuvable dans le texte — le pire des deux mondes.
        for dit in ["Il s'appelle Maul, sur GitHub.", "C'est Mall, l'outil de nettoyage."] {
            let e = extract(dit);
            let noms: Vec<&str> = e.tools.iter().map(|(n, _)| n.as_str()).collect();
            assert!(noms.contains(&"Mole"), "{dit} -> {noms:?}");
        }
    }

    #[test]
    fn mole_est_marque_verifie() {
        let e = extract("Le repo s'appelle Mole, 63 000 étoiles.");
        assert!(e.tools.iter().any(|(n, _)| n == "Mole"), "{:?}", e.tools);
        let (confiance, lien) = verif("Mole").expect("Mole doit être dans VERIFIES");
        assert_eq!(confiance, "haute");
        assert!(lien.contains("tw93/mole"), "{lien}");
    }

    #[test]
    fn chaque_outil_verifie_existe_au_catalogue() {
        for (nom, _, _) in VERIFIES {
            assert!(
                TOOLS.iter().any(|(n, _, _)| n == nom),
                "VERIFIES cite {nom}, absent de TOOLS : la confiance serait perdue"
            );
        }
    }

    #[test]
    fn catalogue_contient_les_outils_vus_a_l_ecran() {
        let t = "Ce repo s'appelle Mole. Ensuite n8n, et Matomo pour les stats. \
                 Modern Web Guidance est un skill Google, k6 mesure la charge.";
        let e = extract(t);
        let noms: Vec<&str> = e.tools.iter().map(|(n, _)| n.as_str()).collect();
        for attendu in ["Mole", "n8n", "Matomo", "Modern Web Guidance", "k6"] {
            assert!(
                noms.iter().any(|n| n.eq_ignore_ascii_case(attendu)),
                "{attendu} attendu, vu {noms:?}"
            );
        }
    }

    #[test]
    fn finds_tools_and_normalises_whisper_errors() {
        let text = "Ce repo GitHub s'appelle Supabase, mais Whisper écrit « base superbe ». \
                    Avec Claude Code et Cursor on va vite.";
        let e = extract(text);
        let names: Vec<&str> = e.tools.iter().map(|(n, _)| n.as_str()).collect();
        assert!(names.contains(&"Supabase"), "Supabase attendu, vu {names:?}");
        assert!(names.contains(&"Claude Code"), "Claude Code attendu, vu {names:?}");
        assert!(names.contains(&"Cursor"), "Cursor attendu, vu {names:?}");
        assert!(names.contains(&"GitHub"), "GitHub attendu, vu {names:?}");
    }

    #[test]
    fn does_not_match_inside_longer_words() {
        // « media » contient « ia », « gptx » contient « gpt » : ni l'un ni
        // l'autre ne doit produire un outil.
        let e = extract("Les media sociaux et un gptx imaginaire.");
        let names: Vec<&str> = e.tools.iter().map(|(n, _)| n.as_str()).collect();
        assert!(!names.contains(&"GPT"), "GPT ne doit pas sortir de « gptx » : {names:?}");
    }

    #[test]
    fn reads_star_counts_in_every_spelling() {
        assert_eq!(parse_stars("38 000 stars sur GitHub"), Some(38000));
        assert_eq!(parse_stars("2 700 étoiles en deux semaines"), Some(2700));
        assert_eq!(parse_stars("313k stars"), Some(313000));
        assert_eq!(parse_stars("250 000 étoiles"), Some(250000));
        assert_eq!(parse_stars("aucun chiffre ici"), None);
    }

    #[test]
    fn does_not_glue_unrelated_number_groups() {
        // Vu dans une vraie transcription : « 2-5-2000-516 stars ». Joindre
        // les groupes donnait 2 005 160 étoiles, chiffre qui n'existe pas.
        let got = parse_stars("2-5-2000-516 stars for this thing");
        assert_ne!(got, Some(2_005_160), "les groupes ne doivent pas être collés");
        assert_eq!(got, Some(516), "le nombre collé au mot est le bon");
    }

    #[test]
    fn keeps_real_links_and_drops_subtitle_credits() {
        let links = extract_links(
            "Le repo est sur github.com et le site 21st.dev, sous-titres par amara.org.",
        );
        assert!(links.contains(&"github.com".to_string()), "{links:?}");
        assert!(links.contains(&"21st.dev".to_string()), "{links:?}");
        assert!(!links.iter().any(|l| l.contains("amara")), "{links:?}");
    }

    #[test]
    fn catalogue_counts_reels_not_occurrences() {
        let entries = vec![
            (1, "Claude Claude Claude et encore Claude.".to_string()),
            (2, "On parle de Supabase et de Claude.".to_string()),
        ];
        let cat = catalogue(&entries);
        let claude = cat.iter().find(|t| t.hit.name == "Claude").unwrap();
        assert_eq!(claude.hit.reels, 2, "un reel ne compte qu'une fois");
        let supabase = cat.iter().find(|t| t.hit.name == "Supabase").unwrap();
        assert_eq!(supabase.hit.reels, 1);
    }

    #[test]
    fn stars_attach_to_the_tool_of_the_same_reel() {
        let entries = vec![(1, "Lightpanda, 38 000 stars sur GitHub.".to_string())];
        let cat = catalogue(&entries);
        let lp = cat.iter().find(|t| t.hit.name == "Lightpanda").unwrap();
        assert_eq!(lp.hit.stars, Some(38000));
    }

    #[test]
    fn stars_are_not_credited_to_a_bystander_tool() {
        // Cas réel : le reel présente ECC (absent du catalogue) et cite Cursor
        // et Codex dans la même phrase. Aucun des deux ne doit hériter des
        // 250 000 étoiles d'ECC.
        let text = "Ça s'appelle ECC et c'est gratuit sur GitHub. Le projet vient de \
                    dépasser les 250 000 étoiles. Tu ouvres clacode, curseur ou codex.";
        let e = extract(text);
        let leaked: Vec<&(String, u32)> = e
            .tool_stars
            .iter()
            .filter(|(_, v)| *v >= 250_000)
            .collect();
        assert!(leaked.is_empty(), "étoiles attribuées à tort : {leaked:?}");
    }

    #[test]
    fn split_sentences_keeps_domains_whole() {
        let s = split_sentences("Le site next.js et le repo github.com marchent.");
        assert_eq!(s.len(), 1, "un domaine ne coupe pas la phrase : {s:?}");
        assert!(s[0].contains("next.js"));
    }
}

#[cfg(test)]
mod decouverte {
    use super::*;

    #[test]
    fn obscura_est_trouve_par_les_etoiles_github() {
        let t = "Arrête de laisser Claude ouvrir Chrome pour tes recherches ! Il y a mieux ! \
                 Et c'est gratuit ! Il s'appelle Obscura, un navigateur fait exprès pour les \
                 agents IA. 36 000 étoiles sur GitHub. Obscura charge une page en 85 ms.";
        let e = super::extract(t);
        let noms: Vec<&str> = e.tools.iter().map(|(n, _)| n.as_str()).collect();
        assert!(noms.iter().any(|n| n.eq_ignore_ascii_case("Obscura")), "trouvé : {noms:?}");
    }

    #[test]
    fn les_noms_lus_a_l_image_entrent_au_catalogue() {
        // Le canal visuel doit livrer les noms que le texte déforme.
        let verifies = charge_noms_verifies();
        if verifies.is_empty() {
            eprintln!("noms_verifies.json absent : test ignoré");
            return;
        }
        let cat = catalogue_avec_verifies(
            &[(1956u64, "3JS. G-Sap.".to_string())],
            &verifies,
            |id| {
                if id == 1956 {
                    "DgaprhGxfsr".to_string()
                } else {
                    String::new()
                }
            },
        );
        let noms: Vec<&str> = cat.iter().map(|t| t.hit.name.as_str()).collect();
        assert!(
            noms.iter().any(|n| *n == "Aceternity UI"),
            "Aceternity UI absent : {noms:?}"
        );
        assert!(noms.iter().any(|n| *n == "Spline"), "Spline absent : {noms:?}");
    }

    #[test]
    fn les_nouveaux_noms_ne_cassent_pas_le_filtre_de_bruit() {
        // « motion » et « spline » existent comme mots ordinaires : sans le
        // garde-fou lower_vocab, ils entreraient dans toute phrase.
        let entries =
            vec![(1u64, "Le motion de la caméra est lent et la spline du tracé est douce.".to_string())];
        let cat = catalogue(&entries);
        let noms: Vec<&str> = cat.iter().map(|t| t.hit.name.as_str()).collect();
        assert!(
            !noms.contains(&"Motion"),
            "Motion doit rester écarté ici : {noms:?}"
        );
        assert!(
            !noms.contains(&"Spline"),
            "Spline doit rester écarté ici : {noms:?}"
        );
    }

    #[test]
    fn une_liste_prononcee_livre_tous_ses_outils() {
        // Transcript réel du reel DgaprhGxfsr : 20 noms, aucun verbe. Le texte
        // tel que Whisper l'a produit ne livrait que 4 outils sur 20.
        let t = "3JS. G-Sap. Spline. Rive. Motion. React 3 Fiber. Lennis. Lottie. \
                 WebGL. Shaders. OGL. TheaterJS. React Bits. Asternity UI. Magic UI. \
                 ShadCN UI. PixyJS. P5JS. BabylonJS. AnimeJS.";
        let e = extract(t);
        let noms: Vec<&str> = e.tools.iter().map(|(n, _)| n.as_str()).collect();
        for attendu in [
            "Three.js",
            "GSAP",
            "Spline",
            "Rive",
            "Motion",
            "R3F",
            "Lenis",
            "Lottie",
            "WebGL",
            "OGL",
            "Theatre.js",
            "React Bits",
            "Aceternity UI",
            "Magic UI",
            "Shadcn UI",
            "PixiJS",
            "p5.js",
            "Babylon.js",
            "Anime.js",
        ] {
            assert!(noms.contains(&attendu), "{attendu} manquant, vu {noms:?}");
        }
    }

    #[test]
    fn un_mot_courant_capitalise_n_est_pas_un_outil() {
        let t = "Il fait beau. Le chat dort. Elle mange. Nous partons.";
        let e = super::extract(t);
        assert!(e.tools.is_empty(), "faux positifs : {:?}", e.tools);
    }

    #[test]
    fn un_domaine_donne_le_nom() {
        let t = "Va voir sur obscura.ai, c'est gratuit.";
        let e = super::extract(t);
        let noms: Vec<&str> = e.tools.iter().map(|(n, _)| n.as_str()).collect();
        assert!(noms.iter().any(|n| n.eq_ignore_ascii_case("Obscura")), "trouvé : {noms:?}");
    }
}

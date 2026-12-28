# Sluis — cibles de fabrication.
#
# Toute cible passe par CARGO, surchargeable. Sur la machine de Gilles, la
# racine ne fait que 48 Go et un target/ Rust la sature : CARGO=kcargo place la
# cible et le registre sur des volumes Docker adossés au disque de 500 Go.
#
#     make ci CARGO=kcargo
#
# En CI le cargo natif convient, le disque y est jetable.

CARGO ?= cargo

.DEFAULT_GOAL := aide

.PHONY: aide setup fmt fmt-check lint test doc ci secret-scan sbom purete contrat \
	contrat-kongruenz depot-kongruenz shellcheck test-tireur test-essais

aide: ## Affiche cette aide
	@grep -hE '^[a-z][a-zA-Z0-9_-]*:.*?## ' $(MAKEFILE_LIST) \
		| awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-14s\033[0m %s\n", $$1, $$2}'

setup: ## Prépare l'environnement de développement
	rustup component add rustfmt clippy 2>/dev/null || true
	@echo "Astuce : sur une machine à petite racine, utilisez CARGO=kcargo."

fmt: ## Formate le code
	$(CARGO) fmt

fmt-check: ## Vérifie le formatage (plancher)
	$(CARGO) fmt --check

lint: ## Clippy en mode bloquant (plancher)
	$(CARGO) clippy --all-targets --all-features -- -D warnings

test: ## Joue tous les tests, dont la gate de pureté du domaine
	$(CARGO) test --all-features

purete: ## Rejoue seule la gate de pureté du domaine
	$(CARGO) test --test purete_domaine

contrat: ## Régénère contrat/depot-cible.v1.json et .v2.json depuis le code (ADR-034, ADR-048)
	@mkdir -p contrat
	$(CARGO) run --quiet --bin sluis -- contract 1 > contrat/depot-cible.v1.json
	$(CARGO) run --quiet --bin sluis -- contract 2 > contrat/depot-cible.v2.json

# Le contrat de Kongruenz se lit dans son dépôt, il ne se recopie pas
# (ADR-047 § 6). Sans la variable, `make test` saute ce test avec un message ;
# cette cible-ci l'exige.
contrat-kongruenz: ## Test de contrat avec Kongruenz (SLUIS_CONTRAT_KONGRUENZ=<kongruenz>/docs/contrat)
	@test -n "$(SLUIS_CONTRAT_KONGRUENZ)" || { \
		echo "SLUIS_CONTRAT_KONGRUENZ absente : chemin du dossier docs/contrat de Kongruenz."; \
		exit 1; }
	SLUIS_CONTRAT_KONGRUENZ="$(SLUIS_CONTRAT_KONGRUENZ)" $(CARGO) test --test contrat_kongruenz

# Le dépôt de Kongruenz se juge en place, il ne se recopie pas : la preuve
# qu'il est conforme au contrat v2 (ADR-048). Sans la variable, `make test`
# saute ce test avec un message ; cette cible-ci l'exige.
depot-kongruenz: ## Kongruenz jugé conforme v2 (SLUIS_DEPOT_KONGRUENZ=<racine du dépôt Kongruenz>)
	@test -n "$(SLUIS_DEPOT_KONGRUENZ)" || { \
		echo "SLUIS_DEPOT_KONGRUENZ absente : chemin de la racine du dépôt Kongruenz."; \
		exit 1; }
	SLUIS_DEPOT_KONGRUENZ="$(SLUIS_DEPOT_KONGRUENZ)" $(CARGO) test --test depot_kongruenz

doc: ## Construit la documentation
	$(CARGO) doc --no-deps

secret-scan: ## Cherche des secrets dans le diff et l'historique (plancher)
	@if command -v gitleaks >/dev/null 2>&1; then \
		gitleaks detect --source . --redact --verbose; \
	else \
		echo "gitleaks absent : gate non jouée en local, la CI la joue."; \
		echo "Installation : https://github.com/gitleaks/gitleaks"; \
	fi

sbom: ## Produit la nomenclature CycloneDX (plancher)
	@if $(CARGO) cyclonedx --version >/dev/null 2>&1; then \
		$(CARGO) cyclonedx --format json; \
	else \
		echo "cargo-cyclonedx absent : gate non jouée en local, la CI la joue."; \
		echo "Installation : cargo install cargo-cyclonedx"; \
	fi

# Les scripts shell livrés. shellcheck local s'il existe, sinon son image :
# on ne saute pas la vérification faute d'outil.
SCRIPTS_SH := tools/tireur-etiquette-signee.sh.example tests/tireur/tests.sh \
	infrastructure/sluis/deployer.sh infrastructure/sluis/archipel.sh \
	infrastructure/sluis/archipel/repetition.sh
SHELLCHECK_IMAGE ?= koalaman/shellcheck:stable

shellcheck: ## shellcheck des scripts du tireur (plancher)
	@if command -v shellcheck >/dev/null 2>&1; then \
		shellcheck --shell=bash $(SCRIPTS_SH); \
	else \
		docker run --rm -v "$(CURDIR):/mnt:ro" -w /mnt $(SHELLCHECK_IMAGE) \
			--shell=bash $(SCRIPTS_SH); \
	fi

# Le harnais exige root et deux comptes (root possède allowed_signers, nobody
# déploie) : il tourne donc dans un conteneur jetable, en local comme en CI,
# et jamais en root sur la machine de travail.
TIREUR_IMAGE ?= debian:stable-slim

test-essais: ## Registre public des essais : règles de saisie, et page à jour
	cd infrastructure/sluis/essais && python3 test_essais.py && python3 -I essais.py publier --verifier

test-tireur: ## Tests du tireur d'étiquette signée (ADR-013), en conteneur
	docker run --rm -v "$(CURDIR):/src:ro" -w /src $(TIREUR_IMAGE) bash -c '\
		apt-get update -qq >/dev/null && \
		DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
			git openssh-client >/dev/null && \
		bash tests/tireur/tests.sh'

ci: fmt-check lint test secret-scan sbom ## Chaîne complète, celle que la CI rejoue
	@echo ""
	@echo "  make ci : vert."
	@echo "  Rappel : les gates absentes en local sont jouées côté serveur."

variable "chemin_etat" {
  description = "Chemin de l'état sur le poste, hors du dépôt."
  type        = string

  validation {
    condition     = !strcontains(var.chemin_etat, "infrastructure/sluis")
    error_message = "L'état ne vit pas dans le dépôt."
  }
}

variable "phrase_etat" {
  description = "Phrase de chiffrement de l'état et des plans."
  type        = string
  sensitive   = true

  validation {
    condition     = length(var.phrase_etat) >= 16
    error_message = "Au moins 16 caractères."
  }
}

variable "projet" {
  description = "Identifiant du projet Public Cloud."
  type        = string
}

variable "ile" {
  description = "Nom court de l'île ; il préfixe tout ce qu'elle loue."
  type        = string

  validation {
    condition     = can(regex("^[a-z][a-z0-9]{1,14}$", var.ile))
    error_message = "Minuscules et chiffres, 2 à 15 caractères."
  }
}

variable "jetable" {
  description = "Vrai pour une île sans donnée, que `archipel.sh detruire` accepte de rendre."
  type        = bool
  default     = false
}

variable "region" {
  description = "Région Public Cloud."
  type        = string
  default     = "GRA11"
}

variable "gabarit" {
  description = "Gabarit de l'instance."
  type        = string

  validation {
    condition     = contains(["d2-2", "d2-4", "d2-8", "b3-8"], var.gabarit)
    error_message = "Gabarit admis : d2-2, d2-4, d2-8 ou b3-8."
  }
}

variable "moteur" {
  description = "Ce qui fait tourner les applications de l'île : docker, ou k3s (un nœud)."
  type        = string
  default     = "docker"

  validation {
    condition     = contains(["docker", "k3s"], var.moteur)
    error_message = "docker ou k3s."
  }
}

variable "image" {
  description = "Nom de l'image du catalogue, résolu au plan. Le rôle socle exige Debian 13."
  type        = string
  default     = "Debian 13"
}

variable "cle_ssh_publique" {
  description = "Clé publique d'administration de cette île, et d'elle seule."
  type        = string

  validation {
    condition     = startswith(var.cle_ssh_publique, "ssh-ed25519 ")
    error_message = "Une clé ed25519."
  }
}

variable "ssh_sources_admises" {
  description = "Sources admises en SSH, en CIDR IPv4. Sans valeur par défaut."
  type        = list(string)

  validation {
    condition     = length(var.ssh_sources_admises) > 0 && alltrue([for c in var.ssh_sources_admises : can(cidrnetmask(c)) && !endswith(c, "/0")])
    error_message = "Au moins une source IPv4 en CIDR, et jamais tout Internet."
  }
}

variable "ports_publics" {
  description = "Ports TCP ouverts à tous. Vide : l'île ne sert rien à Internet."
  type        = list(number)
  default     = []

  validation {
    condition     = !contains(var.ports_publics, 22)
    error_message = "SSH ne s'ouvre qu'à ssh_sources_admises."
  }
}

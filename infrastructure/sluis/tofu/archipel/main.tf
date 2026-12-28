data "ovh_cloud_instance_flavors" "catalogue" {
  service_name = var.projet
  region       = var.region
}

data "ovh_cloud_instance_images" "catalogue" {
  service_name = var.projet
  region       = var.region
}

locals {
  nom = "archipel-${var.ile}"
  gabarit = one([
    for g in data.ovh_cloud_instance_flavors.catalogue.flavors : g.id if g.name == var.gabarit
  ])
  image = one([
    for i in data.ovh_cloud_instance_images.catalogue.images : i.id
    if i.name == var.image && lower(i.status) == "active"
  ])
}

resource "ovh_cloud_ssh_key" "administration" {
  service_name = var.projet
  name         = "${local.nom}-administration"
  public_key   = var.cle_ssh_publique
}

# Premier filtre, devant nftables (rôle socle). Aucune règle entre îles.
resource "ovh_cloud_security_group" "ile" {
  service_name = var.projet
  region       = var.region
  name         = local.nom
  description  = "Entrées admises sur l'île ${var.ile}"

  rule = concat(
    [
      for src in var.ssh_sources_admises : {
        direction        = "INGRESS"
        ethernet_type    = "IPV4"
        protocol         = "TCP"
        port_range_min   = 22
        port_range_max   = 22
        remote_ip_prefix = src
        description      = "SSH d'administration"
      }
    ],
    flatten([
      for v in ["IPV4", "IPV6"] : [
        for port in var.ports_publics : {
          direction        = "INGRESS"
          ethernet_type    = v
          protocol         = "TCP"
          port_range_min   = port
          port_range_max   = port
          remote_ip_prefix = v == "IPV4" ? "0.0.0.0/0" : "::/0"
          description      = "TCP ${port}"
        }
      ]
    ]),
    [
      {
        direction        = "INGRESS"
        ethernet_type    = "IPV4"
        protocol         = "ICMP"
        port_range_min   = null
        port_range_max   = null
        remote_ip_prefix = "0.0.0.0/0"
        description      = "ICMP"
      },
    ],
  )
}

# Pas de `prevent_destroy` : il ne sait pas distinguer une île jetable d'une
# île qui porte des données. C'est `archipel.sh detruire` qui refuse, sur la
# sortie `jetable` de l'état.
resource "ovh_cloud_instance" "ile" {
  service_name       = var.projet
  region             = var.region
  name               = local.nom
  flavor_id          = local.gabarit
  image_id           = local.image
  ssh_key_name       = ovh_cloud_ssh_key.administration.name
  security_group_ids = [ovh_cloud_security_group.ile.id]

  networks = [
    { auto_assign_public_ip = true },
  ]

  lifecycle {
    ignore_changes = [image_id]

    precondition {
      condition     = local.gabarit != null && local.image != null
      error_message = "Gabarit ou image absent du catalogue de cette région."
    }
  }
}

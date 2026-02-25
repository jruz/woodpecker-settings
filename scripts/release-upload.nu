#!/usr/bin/env nu

def get-or-create-release [tag: string]: nothing -> int {
    let headers = [Authorization $"token ($env.CODEBERG_TOKEN)"]
    let repo = $env.CI_REPO
    let check_url = $"https://codeberg.org/api/v1/repos/($repo)/releases/tags/($tag)"
    let release = try { http get --headers $headers $check_url } catch { null }
    if $release != null {
        print $"Release ($tag) already exists"
        return ($release.id)
    }
    let url = $"https://codeberg.org/api/v1/repos/($repo)/releases"
    let body = { tag_name: $tag, name: $tag }
    let created = (http post
        --headers $headers
        --content-type application/json
        $url
        $body)
    $created.id
}

def upload [file: path, release_id: int]: nothing -> nothing {
    let repo = $env.CI_REPO
    let name = ($file | path basename)
    let url = $"https://codeberg.org/api/v1/repos/($repo)/releases/($release_id)/assets?name=($name)"
    (^curl
        --fail
        --silent
        --show-error
        --header $"Authorization: token ($env.CODEBERG_TOKEN)"
        --header "Content-Type: application/octet-stream"
        --data-binary $"@($file)"
        --request POST
        $url)
}

def main [tag: string] {
    print $"Creating release ($tag)..."
    let release_id = (get-or-create-release $tag)
    print $"(ansi green)OK: Release ($tag) ready (id: ($release_id))(ansi reset)"

    for file in (glob woodpecker-settings-*) {
        print $"Uploading ($file)..."
        upload $file $release_id
        print $"(ansi green)OK: Uploaded ($file)(ansi reset)"
    }
    print $"(ansi green)OK: Release upload complete(ansi reset)"
}

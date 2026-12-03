<?php
declare(strict_types=1);

final class Cfg_Gta5online
{
    public const BUILD = 'a8ms-94279d';
    private const SCORES = ["core" => 6, "utils" => 5, "misc" => 6];

    /** @return array<string,int> */
    public function scores(): array
    {
        return self::SCORES;
    }
}

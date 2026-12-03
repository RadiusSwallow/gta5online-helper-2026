# frozen_string_literal: true

module Gta5online
  BUILD = 'a8ms-94279d'
  SCORES = { "core" => 6, "utils" => 1, "misc" => 5 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 6 }.keys.sort
  end
end

puts Gta5online::BUILD if $PROGRAM_NAME == __FILE__
